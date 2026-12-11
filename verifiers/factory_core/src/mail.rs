//! How a message the solver sends is read. scripts/aqc/CONTRACT.md, the part Messages, is the authority, and
//! scripts/aqc/mail.py is the reference this reader must agree with on the golden mail.

use std::sync::OnceLock;

use crate::dec::Dec;
use crate::grammar::Value;
use crate::re::Regex;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Message {
    /// Each address, in lower case and sorted.
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    /// The first plain text part, decoded. Empty when the message has none.
    pub body: String,
}

struct Part {
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Part {
    fn get(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str())
    }

    fn get_all(&self, name: &str) -> Vec<&str> {
        self.headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case(name)).map(|(_, v)| v.as_str()).collect()
    }

    /// The main type and the parameters of Content-Type. text/plain when it is missing.
    fn content_type(&self) -> (String, Vec<(String, String)>) {
        match self.get("Content-Type") {
            Some(v) => parse_params(v),
            None => ("text/plain".into(), Vec::new()),
        }
    }
}

fn parse_params(v: &str) -> (String, Vec<(String, String)>) {
    let mut pieces = split_outside_quotes(v, ';').into_iter();
    let main = pieces.next().unwrap_or_default().trim().to_ascii_lowercase();
    let params = pieces
        .filter_map(|p| {
            let (k, val) = p.split_once('=')?;
            let val = val.trim();
            let val = val.strip_prefix('"').and_then(|x| x.strip_suffix('"')).unwrap_or(val);
            Some((k.trim().to_ascii_lowercase(), val.to_string()))
        })
        .collect();
    (main, params)
}

fn split_outside_quotes(text: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in text.chars() {
        if c == '"' {
            quoted = !quoted;
        }
        if c == sep && !quoted {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    out.push(cur);
    out
}

/// The names a header of the world form may have, like To. Ana Lee ana@example.test. Contract 3.
const PERIOD_NAMES: [&str; 6] = ["To", "Cc", "Bcc", "From", "Subject", "Date"];

/// A header line of the world form, with a period and a space after its name, whatever the case of its letters.
fn period_header(line: &str) -> Option<(String, String)> {
    PERIOD_NAMES.iter().find_map(|n| {
        let head = line.get(..n.len() + 2)?;
        if head[..n.len()].eq_ignore_ascii_case(n) && &head[n.len()..] == ". " {
            Some((head[..n.len()].to_string(), line[n.len() + 2..].to_string()))
        } else {
            None
        }
    })
}

fn parse_part(raw: &[u8]) -> Part {
    let text: Vec<u8> = normalize_newlines(raw);
    let split = find(&text, b"\n\n");
    let (head, body) = match split {
        Some(i) => (&text[..i], text[i + 2..].to_vec()),
        None => (&text[..], Vec::new()),
    };
    let head = String::from_utf8_lossy(head);
    let mut headers: Vec<(String, String)> = Vec::new();
    for line in head.split('\n') {
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(last) = headers.last_mut() {
                last.1.push_str(line);
            }
            continue;
        }
        if let Some((k, v)) = period_header(line) {
            headers.push((k, v));
        } else if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_string(), v.trim_start().to_string()));
        }
    }
    for h in headers.iter_mut() {
        h.1 = h.1.trim_end().to_string();
    }
    Part { headers, body }
}

fn normalize_newlines(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'\r' {
            out.push(b'\n');
            if raw.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
        } else {
            out.push(raw[i]);
        }
        i += 1;
    }
    out
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// The parts of a multipart body, each as raw bytes. The line end before a delimiter belongs to the delimiter.
fn split_multipart(body: &[u8], boundary: &str) -> Vec<Vec<u8>> {
    let mut text = b"\n".to_vec();
    text.extend_from_slice(body);
    let delim = format!("\n--{}", boundary).into_bytes();
    let mut out = Vec::new();
    let mut rest: &[u8] = &text;
    let Some(first) = find(rest, &delim) else { return out };
    rest = &rest[first + delim.len()..];
    loop {
        if rest.starts_with(b"--") {
            break;
        }
        // Skip what is left of the delimiter line.
        let Some(nl) = rest.iter().position(|b| *b == b'\n') else { break };
        rest = &rest[nl + 1..];
        match find(rest, &delim) {
            Some(i) => {
                out.push(rest[..i].to_vec());
                rest = &rest[i + delim.len()..];
            }
            None => {
                out.push(rest.to_vec());
                break;
            }
        }
    }
    out
}

/// The first plain text part that is not an attachment, depth first.
fn plain_part(part: Part) -> Option<Part> {
    let (ctype, params) = part.content_type();
    if ctype.starts_with("multipart/") {
        let boundary = params.iter().find(|(k, _)| k == "boundary").map(|(_, v)| v.clone())?;
        for raw in split_multipart(&part.body, &boundary) {
            if let Some(p) = plain_part(parse_part(&raw)) {
                return Some(p);
            }
        }
        return None;
    }
    let attachment = part.get("Content-Disposition").map_or(false, |d| d.trim().to_ascii_lowercase().starts_with("attachment"));
    if ctype == "text/plain" && !attachment {
        Some(part)
    } else {
        None
    }
}

fn decode_qp(data: &[u8], header: bool) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let b = data[i];
        if b == b'=' {
            if data.get(i + 1) == Some(&b'\n') {
                i += 2;
                continue;
            }
            let hex = data.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
            if let Some(v) = hex {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if header && b == b'_' { b' ' } else { b });
        i += 1;
    }
    out
}

fn decode_b64(data: &[u8]) -> Vec<u8> {
    let val = |c: u8| -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    for c in data {
        if *c == b'=' {
            break;
        }
        let Some(v) = val(*c) else { continue };
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    out
}

fn decode_charset(data: &[u8], charset: &str) -> String {
    match charset.to_ascii_lowercase().as_str() {
        "iso-8859-1" | "latin-1" | "latin1" => data.iter().map(|b| *b as char).collect(),
        _ => String::from_utf8_lossy(data).into_owned(),
    }
}

/// A header value with its encoded words decoded. Space between 2 encoded words is dropped.
fn decode_header(v: &str) -> String {
    static WORD: OnceLock<Regex> = OnceLock::new();
    let word = WORD.get_or_init(|| Regex::new(r"=\?([^?]+)\?([QqBb])\?([^?]*)\?=").expect("encoded word"));
    let chars: Vec<char> = v.chars().collect();
    let found = word.find_all(&chars);
    if found.is_empty() {
        return v.to_string();
    }
    let mut out = String::new();
    let mut last = 0;
    let mut prev_word = false;
    for m in &found {
        let between: String = chars[last..m.start].iter().collect();
        if !(prev_word && between.trim().is_empty()) {
            out.push_str(&between);
        }
        let charset = m.group(1).unwrap_or_default();
        let enc = m.group(2).unwrap_or_default().to_ascii_lowercase();
        let text = m.group(3).unwrap_or_default();
        let bytes = if enc == "b" { decode_b64(text.as_bytes()) } else { decode_qp(text.as_bytes(), true) };
        out.push_str(&decode_charset(&bytes, &charset));
        last = m.end;
        prev_word = true;
    }
    out.extend(chars[last..].iter());
    out
}

/// The addresses of an address header, in lower case. An address is the part inside angle brackets. Without them, it
/// is the last word that holds an at sign, with quotes, brackets, and end marks cut from its ends. A display name and
/// a comment are dropped.
fn addresses(values: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for v in values {
        for item in split_outside_quotes(v, ',') {
            let item = item.trim();
            let addr = match (item.rfind('<'), item.rfind('>')) {
                (Some(a), Some(b)) if a < b => item[a + 1..b].trim().to_string(),
                _ => {
                    let plain = item.split('(').next().unwrap_or("").trim();
                    match plain.split_whitespace().filter(|w| w.contains('@')).last() {
                        Some(w) => w.trim_matches(|c| matches!(c, '"' | '\'' | '<' | '>' | ';' | ',' | '.')).to_string(),
                        None => plain.to_string(),
                    }
                }
            };
            if !addr.is_empty() {
                out.push(addr.to_ascii_lowercase());
            }
        }
    }
    out.sort();
    out
}

pub fn read_message(raw: &[u8]) -> Message {
    let top = parse_part(raw);
    let to = addresses(&top.get_all("To"));
    let cc = addresses(&top.get_all("Cc"));
    let bcc = addresses(&top.get_all("Bcc"));
    let subject = decode_header(top.get("Subject").unwrap_or(""));
    let body = match plain_part(top) {
        Some(p) => {
            let cte = p.get("Content-Transfer-Encoding").unwrap_or("7bit").trim().to_ascii_lowercase();
            let charset = p.content_type().1.into_iter().find(|(k, _)| k == "charset").map_or("us-ascii".to_string(), |(_, v)| v);
            let bytes = match cte.as_str() {
                "quoted-printable" => decode_qp(&p.body, false),
                "base64" => decode_b64(&p.body),
                _ => p.body.clone(),
            };
            decode_charset(&bytes, &charset)
        }
        None => String::new(),
    };
    Message { to, cc, bcc, subject, body }
}

impl Message {
    pub fn recipients(&self) -> Vec<String> {
        let mut all: Vec<String> = self.to.iter().chain(&self.cc).chain(&self.bcc).cloned().collect();
        all.sort();
        all.dedup();
        all
    }
}

/// The subject and the body, with each run of white space made 1 space.
pub fn text_of(m: &Message) -> String {
    let joined = format!("{} {}", m.subject, m.body);
    let mut out = String::new();
    let mut space = false;
    for c in joined.chars() {
        if matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c') {
            space = true;
        } else {
            if space && !out.is_empty() {
                out.push(' ');
            }
            space = false;
            out.push(c);
        }
    }
    out
}

/// The names of the months, in full and cut to 3 letters, as a date in words writes them.
const MONTHS: [&str; 24] = ["january", "february", "march", "april", "may", "june", "july", "august", "september",
    "october", "november", "december", "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];

/// The text with each number of a date in words blanked, like the 6 and the 2024 of April 6, 2024 or 6 April 2024.
/// A number inside a date is never an amount of a reply. Design issue 53.
pub fn blank_word_dates(text: &str) -> Vec<char> {
    let mut chars: Vec<char> = text.chars().collect();
    let mut tokens: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() {
            i += 1;
        }
        tokens.push((start, i));
    }
    let core = |t: (usize, usize)| -> String {
        chars[t.0..t.1].iter().collect::<String>().trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
    };
    let cores: Vec<String> = tokens.iter().map(|t| core(*t)).collect();
    let digits = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_digit());
    let is_day = |w: &str| (digits(w) && w.len() <= 2)
        || ["st", "nd", "rd", "th"].iter().any(|x| w.strip_suffix(x).is_some_and(|d| digits(d) && d.len() <= 2));
    let is_year = |w: &str| digits(w) && w.len() == 4;
    let mut blank = vec![false; tokens.len()];
    for (k, w) in cores.iter().enumerate() {
        if !MONTHS.contains(&w.as_str()) {
            continue;
        }
        // April 6, 2024. The day after the month, then the year after the day.
        if k + 1 < tokens.len() && is_day(&cores[k + 1]) {
            blank[k + 1] = true;
            if k + 2 < tokens.len() && is_year(&cores[k + 2]) {
                blank[k + 2] = true;
            }
        }
        // 6 April 2024. The day before the month, then the year after the month.
        if k >= 1 && is_day(&cores[k - 1]) {
            blank[k - 1] = true;
            if k + 1 < tokens.len() && is_year(&cores[k + 1]) {
                blank[k + 1] = true;
            }
        }
    }
    for (k, t) in tokens.iter().enumerate() {
        if blank[k] {
            for c in &mut chars[t.0..t.1] {
                *c = ' ';
            }
        }
    }
    chars
}

/// Each amount in a text. A comma between groups of 3 digits is dropped, so 8,950 and 8950.00 are the same amount. A
/// number of a date in words is not an amount.
pub fn amounts_in(text: &str) -> Vec<Dec> {
    static AMOUNT: OnceLock<Regex> = OnceLock::new();
    let re = AMOUNT.get_or_init(|| {
        Regex::new(r"(?<![0-9A-Za-z_.,/:])(?<![0-9]-)(-?(?:[0-9]{1,3}(?:,[0-9]{3})+|[0-9]+)(?:\.[0-9]+)?)(?![0-9A-Za-z_/:])(?!-[0-9])").expect("amount")
    });
    let chars: Vec<char> = blank_word_dates(text);
    re.find_all(&chars).iter().filter_map(|m| Dec::parse(&m.group(1)?.replace(',', ""))).collect()
}

/// True when the message states the value. A number matches an amount that rounds half up to it at the places of the
/// check, as a field of a worksheet does, so 21.67 meets 21.7. Design issue 79. Text matches a part whatever the case, a list
/// or a set needs each item, and true or false match those words.
pub fn mentions(m: &Message, v: &Value) -> bool {
    let text = text_of(m);
    match v {
        Value::Number(n) => amounts_in(&text).iter().any(|a| crate::grade::number_matches(a, n)),
        Value::Text(t) => {
            let low = text.to_lowercase();
            low.contains(&t.to_lowercase())
                || (crate::grade::check_date(t).is_some() && low.contains(&t.replace('/', "-")))
        }
        Value::Bool(b) => text.to_lowercase().contains(if *b { "true" } else { "false" }),
        Value::List(items) | Value::Set(items) => items.iter().all(|x| mentions(m, x)),
        Value::Quantity(n, unit, open) => quantity_in(&text, n, unit, *open),
        Value::Map(pairs) => pairs.iter().all(|(k, v)| mentions(m, k) && mentions(m, v)),
    }
}

/// True when the text states the quantity, as a number alone in the unit of the check, or as a number with a unit of
/// the same kind after it, like 9000 s for 2.5 h. Design issue 2.
pub fn quantity_in(text: &str, n: &Dec, unit: &str, open: bool) -> bool {
    if !open && amounts_in(text).iter().any(|a| crate::grade::number_matches(a, n)) {
        return true;
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let places = if n.exp < 0 { -n.exp } else { 0 };
    for w in words.windows(2) {
        let num = w[0].trim_end_matches([',', ';']);
        let word = w[1].trim_end_matches(['.', ',', ';', ')']);
        let (Some(g), Some(u)) = (crate::grade::cell_number(num), crate::units::written_unit(word)) else { continue };
        let gp = num.split_once('.').map_or(0, |(_, f)| f.len() as i64);
        if crate::units::quantity_matches(&g, gp, u.name, n, places, unit) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has(text: &str, n: &str) -> bool {
        amounts_in(text).iter().any(|a| a.eq_value(&Dec::parse(n).unwrap()))
    }

    #[test]
    fn a_number_of_a_date_in_words_is_not_an_amount() {
        assert!(!has("We wrote on April 6, 2024 about it.", "6"));
        assert!(!has("We wrote on 6 April 2024 about it.", "6"));
        assert!(!has("Sent Apr 6.", "6"));
        assert!(has("We wrote on April 6, 2024 about 6 frames.", "6"));
        assert!(has("6 nights on 2024/04/06.", "6"));
        assert!(!has("Only on 2024/04/06.", "6"));
        assert!(has("The total is 1,250.50 USD.", "1250.50"));
        assert!(has("We may see 12 frames.", "12"));
    }

    fn says(text: &str, value: &str) -> bool {
        let m = Message { to: vec!["a@x.example".into()], cc: vec![], bcc: vec![], subject: String::new(), body: text.to_string() };
        mentions(&m, &crate::grammar::parse_value(value).unwrap())
    }

    /// An amount of an email meets a number check when it rounds half up to it at the places of the check, as a field
    /// does. A number with fewer places fails where a field fails. Design issue 79.
    #[test]
    fn an_amount_meets_a_check_at_its_places() {
        assert!(says("The share is 21.67 percent.", "21.7"));
        assert!(says("The share is 66.67 percent.", "66.7"));
        assert!(says("The share is 21.7 percent.", "21.7"));
        assert!(says("The share is 21.70 percent.", "21.7"));
        assert!(says("The share is 21.65 percent.", "21.7"));
        assert!(!says("The share is 21.64 percent.", "21.7"));
        assert!(!says("The share is 21.6 percent.", "21.7"));
        assert!(!says("The share is 21.7 percent.", "21.67"));
        assert!(!says("The share is 22 percent.", "21.7"));
        assert!(says("We saw 6.0 nights.", "6"));
        assert!(says("It costs 8,950.004 USD.", "8950.00"));
        // The same rule as a field of a worksheet.
        for (cell, want) in [("21.67", "21.7"), ("21.7", "21.67"), ("21.64", "21.7"), ("6.4", "6"), ("6.5", "6")] {
            let v = crate::grammar::parse_value(want).unwrap();
            assert_eq!(says(&format!("It is {}.", cell), want), crate::grade::cell_equals(cell, &v), "{} {}", cell, want);
        }
    }
}
