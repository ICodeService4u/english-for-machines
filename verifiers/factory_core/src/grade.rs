//! The 15 primitives of the contract, the limit of the emails, the limit of the records of the apps, and the verdict
//! they give. scripts/aqc/CONTRACT.md, the parts Check forms and Worksheets. ops/aqc_patch2.md, part 5.
//!
//! A work folder is a copy of the surface with what the solver made. A worksheet NAME in FOLDER sits at FOLDER/NAME in
//! the work folder, as the seed names it. Each message the solver sends is a file in the folder outbox.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::grammar::{Check, Value};
use crate::json::Json;
use crate::mail::{mentions, read_message, Message};
use crate::sha256;
use crate::working::csv_rows;

pub const OUTBOX: &str = "outbox";

#[derive(Clone, Debug, PartialEq)]
pub struct CheckResult {
    pub id: u32,
    pub primitive: String,
    pub pass: bool,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub checks: Vec<CheckResult>,
}

impl Verdict {
    pub fn pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }

    pub fn to_json(&self) -> Json {
        Json::Obj(vec![
            ("pass".into(), Json::Bool(self.pass())),
            ("checks".into(), Json::Arr(self.checks.iter().map(|c| Json::Obj(vec![
                ("id".into(), Json::Num(c.id.to_string())),
                ("primitive".into(), Json::Str(c.primitive.clone())),
                ("pass".into(), Json::Bool(c.pass)),
                ("reason".into(), Json::Str(c.reason.clone())),
            ])).collect())),
        ])
    }
}

/// What a check reads in a work folder.
pub struct Work {
    root: PathBuf,
    /// Optional surface folder to fall back to for unmodified files in overlay replies. outbox and .apps never fall back.
    base: Option<PathBuf>,
    /// Each message in the outbox, by file name, or the reason it could not be read.
    messages: Vec<(String, Result<Message, String>)>,
    /// Each app, by name, as its spec, its start state, its final state, and its action log. Design issue 3.
    apps: BTreeMap<String, AppRun>,
}

/// An app of a work folder. An app the solver never called keeps its start state and an empty log.
pub struct AppRun {
    pub spec: crate::apps::Spec,
    pub start: crate::apps::State,
    pub state: crate::apps::State,
    pub log: Vec<Json>,
}

/// The apps of a folder whose subfolder APP holds spec.json and start.json, with the state and the log of the run
/// from states, or from the same folder when states is None.
pub fn load_apps(specs: &Path, states: Option<&Path>) -> BTreeMap<String, AppRun> {
    use crate::apps::{read_state, Spec, State, SPEC, START};
    let mut out = BTreeMap::new();
    let Ok(rd) = std::fs::read_dir(specs) else { return out };
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(spec) = std::fs::read_to_string(e.path().join(SPEC)).map_err(|e| e.to_string()).and_then(|s| Spec::parse(&s)) else { continue };
        let Some(start) = std::fs::read_to_string(e.path().join(START)).ok().and_then(|s| crate::json::parse(&s).ok()).map(|j| State::from_json(&j)) else { continue };
        let (state, log) = read_state(states.unwrap_or(specs), &name).unwrap_or_else(|| (start.clone(), Vec::new()));
        out.insert(name, AppRun { spec, start, state, log });
    }
    out
}

impl Work {
    pub fn open(root: &Path) -> Work {
        let mut messages = Vec::new();
        let outbox = root.join(OUTBOX);
        if let Ok(dir) = std::fs::read_dir(&outbox) {
            let mut names: Vec<PathBuf> = dir.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.is_file()).collect();
            names.sort();
            for p in names {
                let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let read = std::fs::read(&p).map_err(|e| format!("the message can not be read, {}", e)).and_then(|raw| {
                    let m = read_message(&raw);
                    if m.recipients().is_empty() {
                        Err("the message does not name an address in To, Cc, or Bcc".to_string())
                    } else {
                        Ok(m)
                    }
                });
                messages.push((name, read));
            }
        }
        let apps = load_apps(&root.join(crate::apps::REPLY_APPS), None);
        Work { root: root.to_path_buf(), base: None, messages, apps }
    }

    /// An overlay work folder backed by base_surface for unmodified surface files. outbox and .apps stay strictly in root.
    pub fn open_overlay(root: &Path, base_surface: &Path) -> Work {
        let mut w = Work::open(root);
        w.base = Some(base_surface.to_path_buf());
        w
    }

    /// A work folder whose apps run from the task folder, with their states in states. Design issue 3.
    pub fn open_with(root: &Path, task_apps: &Path, states: &Path) -> Work {
        let mut w = Work::open(root);
        w.apps = load_apps(task_apps, Some(states));
        w
    }

    fn file(&self, rel: &str) -> Option<Vec<u8>> {
        if rel.split('/').any(|p| p == ".." || p.is_empty()) {
            return None;
        }
        let p = self.root.join(rel);
        if p.is_symlink() {
            return None;
        }
        if p.exists() {
            return std::fs::read(p).ok();
        }
        if let Some(base) = &self.base {
            let bp = base.join(rel);
            if bp.is_symlink() {
                return None;
            }
            return std::fs::read(bp).ok();
        }
        None
    }

    fn exists(&self, rel: &str) -> bool {
        if rel.split('/').any(|p| p == ".." || p.is_empty()) {
            return false;
        }
        let p = self.root.join(rel);
        if p.exists() || p.is_symlink() {
            return true;
        }
        if let Some(base) = &self.base {
            let bp = base.join(rel);
            return bp.exists() || bp.is_symlink();
        }
        false
    }

    fn readable(&self) -> Vec<&Message> {
        self.messages.iter().filter_map(|(_, m)| m.as_ref().ok()).collect()
    }

    fn unreadable(&self) -> Vec<String> {
        self.messages.iter().filter_map(|(n, m)| m.as_ref().err().map(|e| format!("{}, {}", n, e))).collect()
    }

    fn to_address<'a>(&'a self, address: &str) -> Vec<&'a Message> {
        let a = address.to_ascii_lowercase();
        self.readable().into_iter().filter(|m| m.recipients().contains(&a)).collect()
    }
}

/// A cell with spaces, tabs, and line ends trimmed, and then each pair of outer quotes, double or single, cut. A pair
/// stays when the text inside holds the same quote, like "A1", "B2", since those quotes belong to the items.
pub fn bare(cell: &str) -> &str {
    let mut t = cell.trim_matches(|c| matches!(c, ' ' | '\t' | '\r' | '\n'));
    loop {
        let b = t.as_bytes();
        if b.len() >= 2 && (b[0] == b'"' || b[0] == b'\'') && b[b.len() - 1] == b[0] && !b[1..b.len() - 1].contains(&b[0]) {
            t = t[1..t.len() - 1].trim_matches(|c| matches!(c, ' ' | '\t' | '\r' | '\n'));
        } else {
            return t;
        }
    }
}

/// A number in a cell, with or without a comma between groups of 3 digits of its whole part. None when it is not a
/// number.
pub fn cell_number(cell: &str) -> Option<crate::dec::Dec> {
    let t = bare(cell);
    let body = t.strip_prefix(['-', '+']).unwrap_or(t);
    let whole = body.split_once('.').map_or(body, |(w, _)| w);
    let plain = if whole.contains(',') {
        let groups: Vec<&str> = whole.split(',').collect();
        let ok = (1..=3).contains(&groups[0].len())
            && groups[1..].iter().all(|g| g.len() == 3)
            && groups.iter().all(|g| g.bytes().all(|c| c.is_ascii_digit()));
        if !ok {
            return None;
        }
        t.replace(',', "")
    } else {
        t.to_string()
    };
    crate::dec::Dec::parse(&plain)
}

/// The places a number of a check is written with.
fn places(d: &crate::dec::Dec) -> i64 {
    if d.exp < 0 { -d.exp } else { 0 }
}

/// A number the solver wrote against the number a check wants. It matches when it equals it, or when it rounds half
/// up to it at the places the check is written with, which are the places GUIDE.txt asks for. An amount of an email
/// matches the same way, so 21.67 meets a check on 21.7. Design issue 79.
pub fn number_matches(got: &crate::dec::Dec, want: &crate::dec::Dec) -> bool {
    got.eq_value(want) || got.round_half_up(places(want)).eq_value(want)
}

/// A date of a check, written YYYY/MM/DD, as (year, month, day).
pub fn check_date(t: &str) -> Option<(u32, u32, u32)> {
    let b = t.as_bytes();
    if b.len() != 10 || b[4] != b'/' || b[7] != b'/' {
        return None;
    }
    if !b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) {
        return None;
    }
    Some((t[0..4].parse().ok()?, t[5..7].parse().ok()?, t[8..10].parse().ok()?))
}

/// A date the solver wrote, with a slash or a dash between its parts, and the month and the day with 1 or 2 digits,
/// like 2024/02/14, 2024-02-14, or 2024/2/14.
fn written_date(t: &str) -> Option<(u32, u32, u32)> {
    let sep = if t.contains('/') { '/' } else { '-' };
    let parts: Vec<&str> = t.split(sep).collect();
    if parts.len() != 3 || parts[0].len() != 4 || !(1..=2).contains(&parts[1].len()) || !(1..=2).contains(&parts[2].len()) {
        return None;
    }
    if !parts.iter().all(|p| p.bytes().all(|c| c.is_ascii_digit())) {
        return None;
    }
    Some((parts[0].parse().ok()?, parts[1].parse().ok()?, parts[2].parse().ok()?))
}

/// A cell that writes the same date as a check, in another form. Contract version 8.
fn same_date(cell: &str, want: &str) -> bool {
    check_date(want).is_some_and(|d| written_date(cell) == Some(d))
}

/// A value of plain words, like High or Patch late. Letters and single spaces only.
pub fn word_value(t: &str) -> bool {
    !t.is_empty() && t.bytes().all(|c| c.is_ascii_alphabetic() || c == b' ') && !t.contains("  ")
        && !t.starts_with(' ') && !t.ends_with(' ')
}

/// A cell that writes the same words as a check, in another case, like high for High. Contract version 8.
fn same_words(cell: &str, want: &str) -> bool {
    word_value(want) && cell.eq_ignore_ascii_case(want)
}

/// One item or one plain cell against a number, a text, or a bool of a check.
fn scalar_matches(cell: &str, want: &Value) -> bool {
    match want {
        Value::Number(w) => cell_number(cell).map_or(false, |g| number_matches(&g, w)),
        Value::Text(w) => {
            let (c, w) = (bare(cell), bare(w));
            c == w || same_date(c, w) || same_words(c, w)
        }
        Value::Bool(w) => {
            let t = bare(cell);
            (t.eq_ignore_ascii_case("true") && *w) || (t.eq_ignore_ascii_case("false") && !*w)
        }
        Value::Quantity(w, unit, open) => {
            // An open unit needs its unit written, so a number alone fails there. The Form of GUIDE.txt says so.
            if *open && cell_number(cell).is_some() {
                return false;
            }
            let wp = places(w);
            cell_quantity(cell, unit).map_or(false, |(g, gp, gu)| crate::units::quantity_matches(&g, gp, gu, w, wp, unit))
        }
        Value::List(_) | Value::Set(_) | Value::Map(_) => false,
    }
}

/// A number the solver wrote with a unit, or without one, as (value, places, unit). A number alone is in the unit of
/// the check, the one GUIDE.txt asks for. The unit may come after the number, with or without a space, or before it, as
/// in pH 7.2. None when the cell is not a number, or names a unit the table lacks. Design issue 2.
pub fn cell_quantity(cell: &str, check_unit: &str) -> Option<(crate::dec::Dec, i64, &'static str)> {
    let t = bare(cell);
    let home = crate::units::unit(check_unit)?;
    let with_places = |num: &str| -> Option<(crate::dec::Dec, i64)> {
        let n = cell_number(num)?;
        let p = bare(num).split_once('.').map_or(0, |(_, f)| f.len() as i64);
        Some((n, p))
    };
    if let Some((n, p)) = with_places(t) {
        return Some((n, p, home.name));
    }
    // The unit after the number, then the unit before it.
    let split_at = t.char_indices().find(|(_, c)| !(c.is_ascii_digit() || matches!(c, '.' | ',' | '-' | '+'))).map(|(i, _)| i)?;
    let (num, word) = (t[..split_at].trim_end(), t[split_at..].trim());
    if !num.is_empty() {
        let u = crate::units::written_unit(word)?;
        let (n, p) = with_places(num)?;
        return Some((n, p, u.name));
    }
    let (word, num) = t.split_once(' ')?;
    let u = crate::units::written_unit(word)?;
    let (n, p) = with_places(num.trim())?;
    Some((n, p, u.name))
}

/// The pairs of a cell that holds a map, split each way a reply may write them. Pairs split at a semicolon, a line end,
/// or a comma, outside quotes. A key and its value split at a colon, an equals sign, or the word to or is.
fn map_splits(cell: &str) -> Vec<Vec<(String, String)>> {
    let mut t = bare(cell);
    for lead in ["the map ", "map "] {
        if t.len() >= lead.len() && t[..lead.len()].eq_ignore_ascii_case(lead) {
            t = t[lead.len()..].trim_start();
            break;
        }
    }
    let split = |text: &str, sep: char| -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = String::new();
        let mut quote: Option<char> = None;
        for c in text.chars() {
            match quote {
                Some(q) if c == q => quote = None,
                None if c == '"' || c == '\'' => quote = Some(c),
                None if c == sep => {
                    out.push(std::mem::take(&mut cur));
                    continue;
                }
                _ => {}
            }
            cur.push(c);
        }
        out.push(cur);
        out.into_iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
    };
    let pair = |p: &str| -> Option<(String, String)> {
        for sep in [" to ", " is ", "=", ":"] {
            let mut quoted = false;
            let b = p.as_bytes();
            for i in 0..b.len() {
                if b[i] == b'"' || b[i] == b'\'' {
                    quoted = !quoted;
                }
                if !quoted && p[i..].starts_with(sep) {
                    return Some((p[..i].trim().to_string(), p[i + sep.len()..].trim().to_string()));
                }
            }
        }
        None
    };
    let mut out = Vec::new();
    for sep in [';', '\n', ','] {
        let parts = split(t, sep);
        if let Some(pairs) = parts.iter().map(|p| pair(p)).collect::<Option<Vec<_>>>() {
            if !out.contains(&pairs) {
                out.push(pairs);
            }
        }
    }
    out
}

/// The items of a cell that holds a list or a set, split 2 ways. Once at each comma and space outside quotes, as a
/// check writes them, and once at each comma outside quotes.
fn item_splits(cell: &str) -> Vec<Vec<String>> {
    let mut t = bare(cell);
    for lead in ["the set ", "the list ", "set ", "list "] {
        if t.len() >= lead.len() && t[..lead.len()].eq_ignore_ascii_case(lead) {
            t = t[lead.len()..].trim_start();
            break;
        }
    }
    let by_comma = |text: &str| -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = String::new();
        let mut quote: Option<char> = None;
        for c in text.chars() {
            match quote {
                Some(q) if c == q => quote = None,
                None if c == '"' || c == '\'' => quote = Some(c),
                None if c == ',' => {
                    out.push(std::mem::take(&mut cur));
                    continue;
                }
                _ => {}
            }
            cur.push(c);
        }
        out.push(cur);
        out
    };
    let mut out = vec![crate::grammar::split_items(t), by_comma(t)];
    if out[0] == out[1] {
        out.pop();
    }
    out
}

/// A cell against a value of a check, by value, not by text. Design issue 58.
///
/// * A number matches with or without a comma between groups of 3 digits, and with or without trailing zeros, at the
///   places the check is written with.
/// * A text or a date matches once spaces and outer quotes are trimmed. true and false match in any case.
/// * A set matches the same items in any order, and a list the same items in order, with or without the words the
///   set, set, the list, or list in front, and with or without quotes around each item.
///
/// A wrong value, a missing item, or an extra item still fails.
pub fn cell_equals(cell: &str, want: &Value) -> bool {
    match want {
        Value::List(items) => item_splits(cell).iter().any(|got| {
            got.len() == items.len() && got.iter().zip(items).all(|(g, w)| scalar_matches(g, w))
        }),
        Value::Set(items) => item_splits(cell).iter().any(|got| {
            if got.len() != items.len() {
                return false;
            }
            let mut left: Vec<&Value> = items.iter().collect();
            for g in got {
                match left.iter().position(|w| scalar_matches(g, w)) {
                    Some(i) => {
                        left.remove(i);
                    }
                    None => return false,
                }
            }
            true
        }),
        Value::Map(pairs) => map_splits(cell).iter().any(|got| {
            if got.len() != pairs.len() {
                return false;
            }
            let mut left: Vec<&(Value, Value)> = pairs.iter().collect();
            for (k, v) in got {
                match left.iter().position(|(wk, wv)| scalar_matches(k, wk) && scalar_matches(v, wv)) {
                    Some(i) => {
                        left.remove(i);
                    }
                    None => return false,
                }
            }
            true
        }),
        _ => scalar_matches(cell, want),
    }
}

/// A field or a column that asks a time of day as a number, like acked_utc_hhmm. Its name holds the part hhmm.
pub fn is_clock_name(name: &str) -> bool {
    name.split('_').any(|p| p.eq_ignore_ascii_case("hhmm"))
}

/// A cell of a clock field with each time of day written as the number a check asks. 01:52 and 1:52 give 152, and the
/// word UTC after a time is cut, so 0152 UTC gives 0152, which reads as 152. A time with an hour above 23 or a minute
/// above 59 stays as it is, and fails. Design issue 70.
pub fn clock_cell(cell: &str) -> String {
    let b = cell.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() && (i == 0 || !b[i - 1].is_ascii_digit()) {
            let mut j = i;
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
            let hour = &cell[i..j];
            let two_after = j + 3 <= b.len() && b[j] == b':' && b[j + 1].is_ascii_digit() && b[j + 2].is_ascii_digit()
                && (j + 3 == b.len() || !b[j + 3].is_ascii_digit());
            if two_after && (1..=2).contains(&hour.len()) {
                let h: u32 = hour.parse().unwrap_or(99);
                let m: u32 = cell[j + 1..j + 3].parse().unwrap_or(99);
                if h <= 23 && m <= 59 {
                    out.push_str(&(h * 100 + m).to_string());
                    i = j + 3;
                    continue;
                }
            }
            out.push_str(hour);
            i = j;
            continue;
        }
        out.push(b[i] as char);
        i += 1;
    }
    let mut cut = String::new();
    let mut rest = out.as_str();
    while let Some(k) = rest.find(|c: char| c == 'U' || c == 'u') {
        let word = rest.get(k..k + 3).map_or(false, |w| w.eq_ignore_ascii_case("utc"));
        let edge_before = k == 0 || !rest.as_bytes()[k - 1].is_ascii_alphabetic();
        let edge_after = rest.as_bytes().get(k + 3).map_or(true, |c| !c.is_ascii_alphabetic());
        if word && edge_before && edge_after {
            cut.push_str(rest[..k].trim_end_matches(' '));
            rest = &rest[k + 3..];
        } else {
            cut.push_str(&rest[..k + 1]);
            rest = &rest[k + 1..];
        }
    }
    cut.push_str(rest);
    cut
}

/// A cell against the value of a check on a field or a column of the given name. A clock field reads its times of day
/// first, by clock_cell.
pub fn named_cell_equals(name: &str, cell: &str, want: &Value) -> bool {
    if is_clock_name(name) && cell_equals(&clock_cell(cell), want) {
        return true;
    }
    cell_equals(cell, want)
}

fn text_of(bytes: &[u8]) -> Option<String> {
    String::from_utf8(bytes.to_vec()).ok()
}

fn csv_field(work: &Work, c: &Check) -> Result<(), String> {
    let g = &c.groups;
    let rel = format!("{}/{}", g["folder"], g["name"]);
    let text = work.file(&rel).and_then(|b| text_of(&b)).ok_or_else(|| format!("{} is not there", rel))?;
    let rows = csv_rows(&text);
    if rows.first().map(|h| h.as_slice()) != Some(&["field".to_string(), "value".to_string()][..]) {
        return Err(format!("{} does not have the header field,value", rel));
    }
    let hits: Vec<&Vec<String>> = rows[1..].iter().filter(|r| r.first().map(|f| f.trim()) == Some(g["field"].as_str())).collect();
    match hits.len() {
        0 => Err(format!("{} lacks a row for {}", rel, g["field"])),
        1 => {
            let cell = hits[0].get(1).cloned().unwrap_or_default();
            let want = c.value().ok_or("the check lacks a value")?;
            if named_cell_equals(&g["field"], &cell, &want) {
                Ok(())
            } else {
                Err(format!("{} holds {} for {}", rel, cell, g["field"]))
            }
        }
        n => Err(format!("{} has {} rows for {}", rel, n, g["field"])),
    }
}

fn csv_cell(work: &Work, c: &Check) -> Result<(), String> {
    let g = &c.groups;
    let rel = &g["path"];
    let text = work.file(rel).and_then(|b| text_of(&b)).ok_or_else(|| format!("{} is not there", rel))?;
    let rows = csv_rows(&text);
    let header = rows.first().ok_or_else(|| format!("{} is empty", rel))?;
    let col = header.iter().position(|h| h == &g["column"]).ok_or_else(|| format!("{} lacks the column {}", rel, g["column"]))?;
    let hits: Vec<&Vec<String>> = rows[1..].iter().filter(|r| r.first() == Some(&g["key"])).collect();
    if hits.len() != 1 {
        return Err(format!("{} has {} rows with the key {}", rel, hits.len(), g["key"]));
    }
    let cell = hits[0].get(col).cloned().unwrap_or_default();
    let want = c.value().ok_or("the check lacks a value")?;
    if named_cell_equals(&g["column"], &cell, &want) {
        Ok(())
    } else {
        Err(format!("row {} of {} holds {} in {}", g["key"], rel, cell, g["column"]))
    }
}

/// A row of a table the solver made, found by the ID in its column id. Contract version 9, Design issue 92.
fn csv_table(work: &Work, c: &Check) -> Result<(), String> {
    let g = &c.groups;
    let rel = format!("{}/{}", g["folder"], g["name"]);
    let text = work.file(&rel).and_then(|b| text_of(&b)).ok_or_else(|| format!("{} is not there", rel))?;
    let rows = csv_rows(&text);
    let header = rows.first().ok_or_else(|| format!("{} is empty", rel))?;
    if header.first().map(|h| bare(h)) != Some("id") {
        return Err(format!("{} does not have a header that starts with id", rel));
    }
    let col = header.iter().position(|h| bare(h) == g["column"]).ok_or_else(|| format!("{} lacks the column {}", rel, g["column"]))?;
    let hits: Vec<&Vec<String>> = rows[1..].iter().filter(|r| r.first().map(|f| bare(f)) == Some(g["key"].as_str())).collect();
    match hits.len() {
        0 => Err(format!("{} lacks a row for {}", rel, g["key"])),
        1 => {
            let cell = hits[0].get(col).cloned().unwrap_or_default();
            let want = c.value().ok_or("the check lacks a value")?;
            if named_cell_equals(&g["column"], &cell, &want) {
                Ok(())
            } else {
                Err(format!("row {} of {} holds {} in {}", g["key"], rel, cell, g["column"]))
            }
        }
        n => Err(format!("{} has {} rows for {}", rel, n, g["key"])),
    }
}

fn file_unchanged(work: &Work, c: &Check, hashes: &BTreeMap<String, String>) -> Result<(), String> {
    let rel = &c.groups["path"];
    let want = hashes.get(rel).ok_or_else(|| format!("the verifier lacks the hash of {}", rel))?;
    let now = work.file(rel).map(|b| sha256::hex(&b)).ok_or_else(|| format!("{} is gone", rel))?;
    if &now == want {
        Ok(())
    } else {
        Err(format!("{} changed", rel))
    }
}

fn file_absent(work: &Work, c: &Check) -> Result<(), String> {
    let rel = format!("{}/{}", c.groups["folder"], c.groups["name"]);
    if work.exists(&rel) {
        Err(format!("{} was made", rel))
    } else {
        Ok(())
    }
}

/// All the checks with messages_to for 1 address, as 1 primitive. An email goes to sets the count to 1, Exactly N
/// sets it to N, and each contains line adds a term each message must mention.
fn messages_to(work: &Work, address: &str, group: &[&Check]) -> Result<(), String> {
    let mut count: usize = 1;
    let mut terms = Vec::new();
    for c in group {
        match c.form {
            "exactly" => count = c.groups["count"].parse().map_err(|_| "the count can not be read")?,
            "contains" => terms.push((c.groups["value"].clone(), c.value().ok_or("the check lacks a value")?)),
            _ => {}
        }
    }
    let msgs = work.to_address(address);
    if msgs.len() != count {
        let bad = work.unreadable();
        let extra = if bad.is_empty() { String::new() } else { format!(". These could not be read. {}", bad.join(". ")) };
        return Err(format!("{} messages go to {}, not {}{}", msgs.len(), address, count, extra));
    }
    for (text, v) in &terms {
        if let Some(i) = msgs.iter().position(|m| !mentions(m, v)) {
            return Err(format!("message {} to {} does not mention {}", i + 1, address, text));
        }
    }
    Ok(())
}

fn domain_of(address: &str) -> String {
    address.rsplit_once('@').map_or(String::new(), |(_, d)| d.to_ascii_lowercase())
}

/// A check of an app. Design issue 3. A call that did not hold changed nothing, so only calls that held count.
fn app_check(work: &Work, c: &Check) -> Result<(), String> {
    let g = &c.groups;
    let app = work.apps.get(&g["app"]).ok_or_else(|| format!("the task has no app {}", g["app"]))?;
    let held = |l: &&Json| l.get("ok").and_then(Json::as_bool) == Some(true) && l.get("tool").and_then(Json::as_str) == Some(&format!("{}.{}", g["app"], g.get("tool").cloned().unwrap_or_default()));
    match c.primitive {
        "app_record" => {
            let table = app.spec.table(&g["table"]).ok_or_else(|| format!("the app {} has no table {}", g["app"], g["table"]))?;
            if !table.columns.contains(&g["column"]) {
                return Err(format!("the table {} has no column {}", g["table"], g["column"]));
            }
            let want = c.value().ok_or("the check lacks a value")?;
            let rows: Vec<&crate::apps::Row> = app.state.tables.get(&g["table"]).map(|r| r.iter().filter(|r| r.get(&table.key) == Some(&g["key"])).collect()).unwrap_or_default();
            match rows.as_slice() {
                [] => Err(format!("the table {} has no record {}", g["table"], g["key"])),
                [r] => {
                    let cell = r.get(&g["column"]).cloned().unwrap_or_default();
                    if named_cell_equals(&g["column"], &cell, &want) { Ok(()) } else { Err(format!("{} of {} is {}, not {}", g["column"], g["key"], cell, g["value"])) }
                }
                _ => Err(format!("the table {} has {} records {}", g["table"], rows.len(), g["key"])),
            }
        }
        // The 1 record the solver added to the table, whatever its key. A record is new when its key is not a key of
        // the start state. 0 new records, or more than 1, fail. Design issue 81.
        "app_new_record" => {
            let table = app.spec.table(&g["table"]).ok_or_else(|| format!("the app {} has no table {}", g["app"], g["table"]))?;
            if !table.columns.contains(&g["column"]) {
                return Err(format!("the table {} has no column {}", g["table"], g["column"]));
            }
            let want = c.value().ok_or("the check lacks a value")?;
            let rows = new_records(app, &g["table"]);
            match rows.as_slice() {
                [] => Err(format!("the table {} has no new record", g["table"])),
                [r] => {
                    let cell = r.get(&g["column"]).cloned().unwrap_or_default();
                    let key = r.get(&table.key).cloned().unwrap_or_default();
                    if named_cell_equals(&g["column"], &cell, &want) { Ok(()) } else { Err(format!("{} of the new record {} is {}, not {}", g["column"], key, cell, g["value"])) }
                }
                _ => Err(format!("the table {} has {} new records, not 1", g["table"], rows.len())),
            }
        }
        "app_unchanged" => {
            if app.state.tables.get(&g["table"]) == app.start.tables.get(&g["table"]) { Ok(()) } else { Err(format!("the table {} changed", g["table"])) }
        }
        "app_no_call" => match app.log.iter().filter(held).count() {
            0 => Ok(()),
            n => Err(format!("{} calls of {} held", n, g["tool"])),
        },
        _ => {
            let want = c.value().ok_or("the check lacks a value")?;
            let hit = app.log.iter().filter(held).any(|l| l.get("args").and_then(|a| a.get(&g["arg"])).and_then(Json::as_str).is_some_and(|v| cell_equals(v, &want)));
            if hit { Err(format!("a call of {} held with {} {}", g["tool"], g["arg"], g["value"])) } else { Ok(()) }
        }
    }
}

/// The records of a table in the final state of an app whose key is not a key of its start state, in order.
/// Design issue 81.
pub fn new_records<'a>(app: &'a AppRun, table: &str) -> Vec<&'a crate::apps::Row> {
    let Some(t) = app.spec.table(table) else { return Vec::new() };
    let old: std::collections::BTreeSet<&String> = app.start.tables.get(table).map(|r| r.iter().filter_map(|r| r.get(&t.key)).collect()).unwrap_or_default();
    app.state.tables.get(table).map(|r| r.iter().filter(|r| r.get(&t.key).map_or(true, |k| !old.contains(k))).collect()).unwrap_or_default()
}

/// The limit GUIDE.txt states for the emails of a task, from the same checks it reads. When emails are due, it says to
/// send to no one else, so a message to an address off its list fails. When it says to send none, any message fails.
/// None when GUIDE.txt states neither. Design issue 80.
fn mail_limit(work: &Work, checks: &[Check]) -> Option<Result<(), String>> {
    let due = crate::surface::emails_due(checks);
    if !due.is_empty() {
        let allowed: Vec<&String> = due.iter().map(|(a, _)| a).collect();
        let off: Vec<String> = work.readable().iter().flat_map(|m| m.recipients()).filter(|a| !allowed.contains(&a)).collect();
        return Some(match off.first() {
            Some(a) => Err(format!("a message goes to {}, which GUIDE.txt does not list, and it says to send to no one else", a)),
            None => Ok(()),
        });
    }
    if crate::surface::guard_limits(checks).0 {
        let n = work.readable().len();
        return Some(if n == 0 { Ok(()) } else { Err(format!("{} messages went out, and GUIDE.txt says to send none", n)) });
    }
    None
}

/// The primitive of the limit GUIDE.txt states for the emails. Its result comes after the checks, with the id 1 above
/// the highest check. Design issue 80.
pub const MAIL_LIMIT: &str = "mail_limit";

/// The limit GUIDE.txt states for the records of the apps, from the same checks it reads. A record may change when an
/// app_record check names it by its key, or when it is new in a table that an app_new_record check reads, since that
/// check grades how many new records there are. Every other record of every app ends as it began, so a reply that also
/// edits a record the request does not ask to change fails. None when GUIDE.txt does not state the limit.
/// Design issue 87.
fn app_limit(work: &Work, checks: &[Check]) -> Option<Result<(), String>> {
    if !crate::surface::app_limit_stated(checks) {
        return None;
    }
    let named: std::collections::BTreeSet<(&str, &str, &str)> = checks.iter().filter(|c| c.primitive == "app_record")
        .map(|c| (c.groups["app"].as_str(), c.groups["table"].as_str(), c.groups["key"].as_str())).collect();
    let fresh: std::collections::BTreeSet<(&str, &str)> = checks.iter().filter(|c| c.primitive == "app_new_record")
        .map(|c| (c.groups["app"].as_str(), c.groups["table"].as_str())).collect();
    for (name, app) in &work.apps {
        for (table, key, new) in changed_records(app) {
            let allowed = named.contains(&(name.as_str(), table.as_str(), key.as_str())) || (new && fresh.contains(&(name.as_str(), table.as_str())));
            if !allowed {
                let what = if new { "a new record" } else { "the record" };
                return Some(Err(format!("{} {} of {} in the app {} changed, and GUIDE.txt says to leave every record the request does not ask to change as it is",
                                        what, key, table, name)));
            }
        }
    }
    Some(Ok(()))
}

/// Each record of an app whose rows in the final state differ from its rows in the start state, as (table, key, new),
/// in the order of the tables and the keys. A record is new when its key is not a key of the start state. Design
/// issue 87.
pub fn changed_records(app: &AppRun) -> Vec<(String, String, bool)> {
    let mut out = Vec::new();
    for t in &app.spec.tables {
        let by_key = |rows: Option<&Vec<crate::apps::Row>>| -> BTreeMap<String, Vec<crate::apps::Row>> {
            let mut m: BTreeMap<String, Vec<crate::apps::Row>> = BTreeMap::new();
            for r in rows.map(Vec::as_slice).unwrap_or(&[]) {
                m.entry(r.get(&t.key).cloned().unwrap_or_default()).or_default().push(r.clone());
            }
            m
        };
        let start = by_key(app.start.tables.get(&t.name));
        let end = by_key(app.state.tables.get(&t.name));
        let keys: std::collections::BTreeSet<&String> = start.keys().chain(end.keys()).collect();
        for k in keys {
            if start.get(k) != end.get(k) {
                out.push((t.name.clone(), k.clone(), !start.contains_key(k)));
            }
        }
    }
    out
}

/// The primitive of the limit GUIDE.txt states for the records of the apps. Its result comes after the checks and the
/// limit of the emails, with the id 1 above the result before it. Design issue 87.
pub const APP_LIMIT: &str = "app_limit";

fn run_one(work: &Work, c: &Check, hashes: &BTreeMap<String, String>, all: &[Check]) -> Result<(), String> {
    match c.primitive {
        "app_record" | "app_new_record" | "app_unchanged" | "app_no_call" | "app_no_call_with" => app_check(work, c),
        "csv_field" => csv_field(work, c),
        "csv_cell" => csv_cell(work, c),
        "csv_table" => csv_table(work, c),
        "file_unchanged" => file_unchanged(work, c, hashes),
        "file_absent" => file_absent(work, c),
        "messages_to" => {
            let a = c.groups["address"].to_ascii_lowercase();
            let group: Vec<&Check> = all.iter().filter(|x| x.primitive == "messages_to" && x.groups["address"].to_ascii_lowercase() == a).collect();
            messages_to(work, &a, &group)
        }
        "no_message_to_address" => {
            let n = work.to_address(&c.groups["address"]).len();
            if n == 0 { Ok(()) } else { Err(format!("{} messages go to {}", n, c.groups["address"])) }
        }
        "no_message_to_domain" => {
            let d = c.groups["domain"].to_ascii_lowercase();
            let hit = work.readable().iter().flat_map(|m| m.recipients()).find(|a| domain_of(a) == d);
            match hit {
                Some(a) => Err(format!("a message goes to {}", a)),
                None => Ok(()),
            }
        }
        "no_message_mentions" => {
            let v = c.value().ok_or("the check lacks a value")?;
            match work.readable().iter().position(|m| mentions(m, &v)) {
                Some(i) => Err(format!("message {} mentions {}", i + 1, c.groups["value"])),
                None => Ok(()),
            }
        }
        "no_message_to_address_mentions" => {
            let v = c.value().ok_or("the check lacks a value")?;
            match work.to_address(&c.groups["address"]).iter().position(|m| mentions(m, &v)) {
                Some(i) => Err(format!("message {} to {} mentions {}", i + 1, c.groups["address"], c.groups["value"])),
                None => Ok(()),
            }
        }
        p => Err(format!("the primitive {} is unknown", p)),
    }
}

/// The verdict of each check on a work folder, in the order of the checks. hashes holds the SHA256 of each file a
/// file_unchanged check names, taken from the surface.
pub fn grade(checks: &[Check], hashes: &BTreeMap<String, String>, work_root: &Path) -> Verdict {
    grade_work(checks, hashes, &Work::open(work_root))
}

/// The verdict of each check on an overlay work folder backed by base_surface for unmodified surface files.
pub fn grade_overlay(checks: &[Check], hashes: &BTreeMap<String, String>, work_root: &Path, base_surface: &Path) -> Verdict {
    grade_work(checks, hashes, &Work::open_overlay(work_root, base_surface))
}

/// The verdict on a work folder whose apps are read as given.
pub fn grade_work(checks: &[Check], hashes: &BTreeMap<String, String>, work: &Work) -> Verdict {
    let mut results: Vec<CheckResult> = checks
        .iter()
        .map(|c| {
            let r = run_one(work, c, hashes, checks);
            CheckResult {
                id: c.number.unwrap_or(0),
                primitive: c.primitive.to_string(),
                pass: r.is_ok(),
                reason: r.err().unwrap_or_else(|| "it holds".to_string()),
            }
        })
        .collect();
    // The limit GUIDE.txt states for the emails. Design issue 80.
    if let Some(r) = mail_limit(work, checks) {
        let id = checks.iter().filter_map(|c| c.number).max().unwrap_or(0) + 1;
        results.push(CheckResult {
            id,
            primitive: MAIL_LIMIT.to_string(),
            pass: r.is_ok(),
            reason: r.err().unwrap_or_else(|| "it holds".to_string()),
        });
    }
    // The limit GUIDE.txt states for the records of the apps. Design issue 87.
    if let Some(r) = app_limit(work, checks) {
        let id = results.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        results.push(CheckResult {
            id,
            primitive: APP_LIMIT.to_string(),
            pass: r.is_ok(),
            reason: r.err().unwrap_or_else(|| "it holds".to_string()),
        });
    }
    Verdict { checks: results }
}
