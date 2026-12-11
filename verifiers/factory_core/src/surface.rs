//! The surface, what the solver sees, and the digest of a folder. ops/aqc_patch2.md, part 6.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::grade::OUTBOX;
use crate::grammar::{parse_value, Check, Value};
use crate::sha256;
use crate::working::csv_rows;

pub const GUIDE: &str = "GUIDE.txt";

/// Each file under a folder, as a path from it with slashes, sorted. Links are left out.
pub fn files_under(root: &Path) -> Vec<String> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_symlink() {
                continue;
            }
            if p.is_dir() {
                walk(root, &p, out);
            } else if p.is_file() {
                if let Ok(rel) = p.strip_prefix(root) {
                    out.push(rel.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect::<Vec<_>>().join("/"));
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

/// The digest of a folder. For each file in sorted order, its path, a 0 byte, the SHA256 of the file in hex, and a
/// line feed, all hashed with SHA256.
pub fn digest(root: &Path) -> String {
    let mut data = Vec::new();
    for rel in files_under(root) {
        let bytes = std::fs::read(root.join(&rel)).unwrap_or_default();
        data.extend_from_slice(rel.as_bytes());
        data.push(0);
        data.extend_from_slice(sha256::hex(&bytes).as_bytes());
        data.push(b'\n');
    }
    sha256::hex(&data)
}

/// Write bytes to path after unlinking any existing file so hard-linked source files are never mutated.
pub fn write_detached(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
    std::fs::write(path, bytes)
}

pub fn write(root: &Path, rel: &str, bytes: &[u8]) -> std::io::Result<()> {
    write_detached(&root.join(rel), bytes)
}

/// A CSV cell, quoted when it holds a comma, a quote, or a line end.
pub fn csv_cell(v: &str) -> String {
    if v.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

pub fn csv_text(rows: &[Vec<String>]) -> String {
    rows.iter().map(|r| r.iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(",") + "\n").collect()
}

/// The worksheets the checks name, each by its path, with its fields in the order the checks name them.
pub fn worksheets(checks: &[Check]) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in checks.iter().filter(|c| c.primitive == "csv_field") {
        let path = format!("{}/{}", c.groups["folder"], c.groups["name"]);
        let fields = out.entry(path).or_default();
        if !fields.contains(&c.groups["field"]) {
            fields.push(c.groups["field"].clone());
        }
    }
    out
}

/// How each field of each worksheet is written, from the value of its first check, as a sentence for GUIDE.txt. It
/// names the kind and the form a grader reads, never the value.
pub fn field_formats(checks: &[Check]) -> BTreeMap<(String, String), String> {
    let mut out = BTreeMap::new();
    for c in checks.iter().filter(|c| c.primitive == "csv_field") {
        let key = (format!("{}/{}", c.groups["folder"], c.groups["name"]), c.groups["field"].clone());
        if out.contains_key(&key) {
            continue;
        }
        if let Some(form) = named_form(&c.groups["field"], c) {
            out.insert(key, form);
        }
    }
    out
}

/// The form of the value of a check on a field or a column of the given name. A clock name keeps CLOCK_FORM.
fn named_form(name: &str, c: &Check) -> Option<String> {
    let raw = c.groups.get("value").cloned().unwrap_or_default();
    let v = parse_value(&raw)?;
    Some(match (&v, crate::grade::is_clock_name(name)) {
        (Value::Number(_), true) => CLOCK_FORM.to_string(),
        (Value::List(_) | Value::Set(_), true) => format_of(&v, &raw).replace("each item as a number", "each item as a time of day like 0930"),
        _ => format_of(&v, &raw),
    })
}

/// The tables the checks name, each by its path, with its columns in the order the checks first name them. The
/// header of a table is id, then these columns. Design issue 92.
pub fn tables(checks: &[Check]) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in checks.iter().filter(|c| c.primitive == "csv_table") {
        let path = format!("{}/{}", c.groups["folder"], c.groups["name"]);
        let columns = out.entry(path).or_default();
        if c.groups["column"] != TABLE_ID && !columns.contains(&c.groups["column"]) {
            columns.push(c.groups["column"].clone());
        }
    }
    out
}

/// The first column of each table. It holds the ID of the item of each row.
pub const TABLE_ID: &str = "id";

/// The header row of a table.
pub fn table_header(columns: &[String]) -> Vec<String> {
    let mut h = vec![TABLE_ID.to_string()];
    h.extend(columns.iter().cloned());
    h
}

/// How each column of each table is written, as a sentence for GUIDE.txt. It names the kind and the form, never a KEY
/// or a value. It reads the first check of the column, but for a number it reads the check whose value has the most
/// places, so a column of money whose first row is 0 still asks for 2 places. Design issue 48.
pub fn column_formats(checks: &[Check]) -> BTreeMap<(String, String), String> {
    let mut pick: BTreeMap<(String, String), (i64, &Check)> = BTreeMap::new();
    for c in checks.iter().filter(|c| c.primitive == "csv_table") {
        let key = (format!("{}/{}", c.groups["folder"], c.groups["name"]), c.groups["column"].clone());
        let raw = c.groups.get("value").cloned().unwrap_or_default();
        let places = match parse_value(&raw) {
            Some(Value::Number(_)) => crate::dec::Dec::places_of(raw.trim_start_matches('-')),
            _ => -1,
        };
        match pick.get(&key) {
            Some((best, _)) if *best >= places => {}
            Some((best, _)) if *best < 0 => {}
            _ => {
                pick.insert(key, (places, c));
            }
        }
    }
    let mut out = BTreeMap::new();
    for (key, (_, c)) in pick {
        if let Some(form) = named_form(&key.1, c) {
            out.insert(key, form);
        }
    }
    out
}

/// How each column of an app that a check reads is written, by (app, table, column), as a sentence for GUIDE.txt. A
/// number takes the most places of its checks. It names the kind and the form, never a KEY or a value, so a solver who
/// sets an assignee knows to write the full name, not the staff ID. Design issue 55.
pub fn app_formats(checks: &[Check]) -> BTreeMap<(String, String, String), String> {
    let mut pick: BTreeMap<(String, String, String), (i64, &Check)> = BTreeMap::new();
    for c in checks.iter().filter(|c| c.primitive == "app_record" || c.primitive == "app_new_record") {
        let key = (c.groups["app"].clone(), c.groups["table"].clone(), c.groups["column"].clone());
        let raw = c.groups.get("value").cloned().unwrap_or_default();
        let places = match parse_value(&raw) {
            Some(Value::Number(_)) => crate::dec::Dec::places_of(raw.trim_start_matches('-')),
            _ => -1,
        };
        match pick.get(&key) {
            Some((best, _)) if *best >= places || *best < 0 => {}
            _ => {
                pick.insert(key, (places, c));
            }
        }
    }
    let mut out = BTreeMap::new();
    for (key, (_, c)) in pick {
        if let Some(form) = named_form(&key.2, c) {
            out.insert(key, form);
        }
    }
    out
}

/// The line of GUIDE.txt for a task whose checks read an app. A check that a record keeps its start state is a guard,
/// and a guard never grades a limit the guide does not state. Design issue 70. The grade holds the limit, with the
/// kind app_limit. Design issue 87.
pub const KEEP_APP_RECORDS: &str = "In each app, change only the records the request asks you to change. Leave every other record as it is.";

/// True when GUIDE.txt states the limit of the records of the apps, that is when a check reads an app. The guide and
/// the grade both read it, so they never differ. Design issue 87.
pub fn app_limit_stated(checks: &[Check]) -> bool {
    checks.iter().any(|c| c.primitive.starts_with("app_"))
}

/// The line that states the limit of the guards of an app, or nothing when no check reads an app.
pub fn app_keep_text(checks: &[Check]) -> String {
    if app_limit_stated(checks) {
        format!("\n{}\n", KEEP_APP_RECORDS)
    } else {
        String::new()
    }
}

/// The words of a form for a task with apps. The source files of an app leave the surface, so a value may sit only in
/// an app, like the status queued of the app queue. Design issue 88.
pub fn apps_wording(form: &str) -> String {
    form.replace("as the files write it", "as the files or the apps write it")
        .replace("as the files write them", "as the files or the apps write them")
}

/// The form of an app field whose column takes a closed set of values in the spec of its app. It lists every value of
/// the set, as the spec does, so it never points at 1 of them. Design issue 88.
fn closed_form(values: &[String]) -> String {
    let list = match values {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{}, or {}", rest.join(", "), last),
    };
    format!("1 of the values {}, written as the app writes them, without quotes", list)
}

/// The part of GUIDE.txt that gives the form of each app field a check reads. Empty when no check reads an app. A
/// column with a closed set of values in the spec of its app lists the set. Any other field is written as the files or
/// the apps write it. Design issue 88.
pub fn app_forms_text(checks: &[Check], specs: &[&crate::apps::Spec]) -> String {
    let forms = app_formats(checks);
    if forms.is_empty() {
        return String::new();
    }
    let mut g = String::from("\nWhen you set or make a record of an app, write each field below in the form its line gives.\n");
    for ((app, table, column), form) in forms {
        let rule = specs.iter().find(|s| s.name == app).and_then(|s| s.table(&table))
            .and_then(|t| t.writable.iter().find(|(c, _)| c == &column)).map(|(_, r)| r);
        let form = match rule {
            Some(crate::apps::Rule::Enum(values)) if !values.is_empty() => closed_form(values),
            _ => apps_wording(&form),
        };
        g.push_str(&format!("* {} of {} in the app {} is {}.\n", column, table, app, form));
    }
    g
}

/// The form of a field that asks a time of day, like acked_utc_hhmm. Design issue 70.
pub const CLOCK_FORM: &str = "a time of day on the 24 hour clock in UTC, as the hour and the minute, like 0930 or 09:30 for half past 9 in the morning";

fn number_form(raw: &str) -> String {
    match crate::dec::Dec::places_of(raw.trim_start_matches('-')) {
        0 => "a whole number".to_string(),
        1 => "a number with 1 place after the point".to_string(),
        n => format!("a number with {} places after the point", n),
    }
}

/// The form of a text field. A field that wants an ID, like a staff or an asset ID, says so, so a solver that names
/// the right person or thing by name does not fail on the form alone. It never shows the letters of the ID, since a
/// trap may turn on which kind of ID is right. A field that wants words says it is not an ID. Design issue 28.
fn text_form(t: &str) -> String {
    let b = t.as_bytes();
    let letters = b.iter().take_while(|c| c.is_ascii_alphabetic()).count();
    let is_id = letters >= 1 && letters < b.len() && b[letters..].iter().all(|c| c.is_ascii_digit());
    if is_id {
        "an ID, written as the files write it, with its letters and digits alone, never a name".to_string()
    } else if crate::grade::check_date(t).is_some() {
        "a date, written YYYY/MM/DD, like 2024/01/31".to_string()
    } else if !t.bytes().any(|c| c.is_ascii_digit()) {
        "text in words, written as the files write them, without quotes, not an ID".to_string()
    } else {
        "text, written without quotes".to_string()
    }
}

fn format_of(v: &Value, raw: &str) -> String {
    match v {
        Value::Number(_) => format!("{}, written as digits alone, without a unit, a currency sign, or a comma", number_form(raw)),
        Value::Text(t) => text_form(t),
        Value::Bool(_) => "true or false".to_string(),
        // A quantity names its unit, and the other units of its kind, so a right value in any of them passes.
        // Design issue 2.
        Value::Quantity(_, unit, true) => {
            let num = raw.trim_start_matches("the quantity ").split(' ').next().unwrap_or("");
            let all: Vec<&str> = crate::units::equivalents(unit).iter().map(|u| u.name).collect();
            format!("{} with its unit written after it, in any of the units {}, like 12 {}. A number without its unit fails", number_form(num), all.join(", "), unit)
        }
        Value::Quantity(_, unit, false) => {
            let num = raw.split(' ').next().unwrap_or("");
            let others: Vec<&str> = crate::units::equivalents(unit).iter().skip(1).map(|u| u.name).collect();
            let also = if others.is_empty() { String::new() } else {
                format!(". A value in another unit of the same kind, {}, passes too, with its unit written after it", others.join(", "))
            };
            format!("{} in the unit {}, written as digits, with the unit {} after it or alone{}", number_form(num), unit, unit, also)
        }
        Value::Map(pairs) => {
            let key = match pairs.first().map(|p| &p.0) {
                Some(Value::Text(t)) if text_form(t).starts_with("an ID") => "an ID as the files write it",
                Some(Value::Text(_)) => "a name as the files write it",
                _ => "a number",
            };
            let val = match pairs.first().map(|p| &p.1) {
                Some(w @ Value::Quantity(..)) => format_of(w, &raw.split(" to ").nth(1).unwrap_or("").split(", ").next().unwrap_or("").to_string()),
                Some(Value::Text(t)) => text_form(t),
                Some(Value::Number(_)) => {
                    let first = raw.split(" to ").nth(1).unwrap_or("").split(", ").next().unwrap_or("").to_string();
                    number_form(&first)
                }
                _ => "a value".to_string(),
            };
            format!("a map of pairs, in any order. Each pair is the key, {}, then a colon and a space, then the value, {}. Put a semicolon and a space between pairs, like A1: 3; B2: 5", key, val)
        }
        Value::List(items) | Value::Set(items) => {
            let (word, order) = if matches!(v, Value::Set(_)) { ("set", "in any order") } else { ("list", "in order") };
            let text = items.iter().any(|x| matches!(x, Value::Text(_)));
            let example = if text { format!("the {} \"A1\", \"B2\"", word) } else { format!("the {} 1, 2", word) };
            let item = match items.first() {
                Some(Value::Text(t)) if crate::grade::check_date(t).is_some() => "each item a date written YYYY/MM/DD, in double quotes",
                Some(Value::Text(t)) if text_form(t).starts_with("an ID") => "each item an ID as the files write it, in double quotes",
                _ if text => "each item in double quotes",
                _ => "each item as a number",
            };
            format!("a {} of items, {}. Write the {}, then {}, with a comma and a space between items, like {}", word, order, word, item, example)
        }
    }
}

/// The world files of the manifest, by path.
pub fn manifest_paths(folder: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(folder.join("manifest.csv")).unwrap_or_default();
    let rows = csv_rows(&text);
    let Some(i) = rows.first().and_then(|h| h.iter().position(|x| x == "path")) else { return Vec::new() };
    let mut out: Vec<String> = rows[1..].iter().filter_map(|r| r.get(i).cloned()).filter(|p| p.starts_with("world/")).collect();
    out.sort();
    out
}

/// The emails a seed wants, as (address, count), in the order of the checks. An address appears once. Exactly N sets
/// the count, and any other line of messages_to means 1.
pub fn emails_due(checks: &[Check]) -> Vec<(String, usize)> {
    let mut out: Vec<(String, usize)> = Vec::new();
    for c in checks.iter().filter(|c| c.primitive == "messages_to") {
        let Some(addr) = c.groups.get("address") else { continue };
        let key = addr.to_ascii_lowercase();
        let count = if c.form == "exactly" { c.groups.get("count").and_then(|n| n.parse().ok()) } else { None };
        match out.iter_mut().find(|(a, _)| *a == key) {
            Some(slot) => {
                if let Some(n) = count {
                    slot.1 = n;
                }
            }
            None => out.push((key, count.unwrap_or(1))),
        }
    }
    out
}

/// The places each number of an email must be written with, by address, from the numbers its contains checks hold.
/// An item of a list, a set, or a map counts, and so does the number of a quantity. A whole number needs no line,
/// and an address whose numbers are all whole gets none. Design issue 79.
fn number_places(v: &Value, raw: &str, out: &mut std::collections::BTreeSet<i64>) {
    match v {
        Value::Number(_) | Value::Quantity(..) => {
            let num = raw.trim_start_matches("the quantity ").split(' ').next().unwrap_or("");
            out.insert(crate::dec::Dec::places_of(num.trim_start_matches('-')));
        }
        Value::List(_) | Value::Set(_) | Value::Map(_) => {
            let body = raw.splitn(3, ' ').nth(2).unwrap_or("");
            for item in crate::grammar::split_items(body) {
                for part in item.split(" to ") {
                    if let Some(x) = parse_value(part) {
                        if matches!(x, Value::Number(_) | Value::Quantity(..)) {
                            number_places(&x, part, out);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// The line of GUIDE.txt under an email due that gives the places of its numbers, by address. It reuses the words of
/// the form of a field, like a number with 1 place after the point, and never names a value. Design issue 79.
pub fn email_places(checks: &[Check]) -> BTreeMap<String, String> {
    let mut places: BTreeMap<String, std::collections::BTreeSet<i64>> = BTreeMap::new();
    for c in checks.iter().filter(|c| c.form == "contains") {
        let raw = c.groups.get("value").cloned().unwrap_or_default();
        let Some(v) = parse_value(&raw) else { continue };
        number_places(&v, &raw, places.entry(c.groups["address"].to_ascii_lowercase()).or_default());
    }
    let mut out = BTreeMap::new();
    for (addr, set) in places {
        let more: Vec<i64> = set.into_iter().filter(|p| *p > 0).collect();
        let line = match more.as_slice() {
            [] => continue,
            [p] => format!("  * Write each number it gives as {}. A count stays a whole number.\n", number_form(&format!("0.{}", "0".repeat(*p as usize)))),
            many => {
                let words: Vec<String> = many.iter().map(|p| p.to_string()).collect();
                format!("  * Write each number it gives as a number with {} places after the point, as the request needs. A count stays a whole number.\n", words.join(" or "))
            }
        };
        out.insert(addr, line);
    }
    out
}

/// The words GUIDE.txt says of each table, after its path and header. Design issue 92.
pub const TABLE_ROWS: &str = "Write 1 row for each item of your answer, with the ID of the item in the column id, as the files write it.";

/// The words GUIDE.txt says after the list of emails. The grader counts a message for each address in its To, Cc, and
/// Bcc, and each check that forbids reads them all. Design issue 93.
/// The line of GUIDE.txt when a check forbids an email and no email is due. A guard must never grade a limit the
/// guide does not state. Design issue 52.
pub const NO_EMAIL: &str = "This task asks for no email. Send none, not even a reply to a message in world.";

/// The line of GUIDE.txt when a check wants a file of world kept as it is. Design issue 52.
pub const OUTBOX_PLACE: &str = "The folder outbox sits at the top of your work folder, beside GUIDE.txt and the folder world. Never put it inside world.";

pub const KEEP_FILES: &str = "Change only the worksheets and tables this guide names, and the folder outbox. Leave every other file of world as it is.";

/// How an email writes a number and a date, so the grader reads each as the value it is. Design issue 53.
pub const EMAIL_FORMS: &str = "In an email, write each number in digits, never in words, and each date as YYYY/MM/DD.";

pub const EMAIL_COUNT: &str = "Send each address above the number of emails its line gives, and send to no one else. Every address in To, Cc, and Bcc counts as a recipient, so an email that copies an address counts as 1 of the emails to that address.";

/// A form note of the part Forms of a seed, as a sentence. Its first letter is a capital, and it ends with 1 period.
pub fn note_sentence(note: &str) -> String {
    let t = note.trim().trim_end_matches('.').trim_end();
    let mut c = t.chars();
    match c.next() {
        Some(f) => format!("{}{}.", f.to_ascii_uppercase(), c.as_str()),
        None => String::new(),
    }
}

/// A line of GUIDE.txt for a field or a column, with its form and, when the seed gives one, its note.
fn form_line(name: &str, form: &str, forms: &BTreeMap<String, String>) -> String {
    match forms.get(name).map(|n| note_sentence(n)).filter(|n| !n.is_empty()) {
        Some(note) => format!("  * {} is {}. {}\n", name, form, note),
        None => format!("  * {} is {}.\n", name, form),
    }
}

#[allow(clippy::too_many_arguments)]
fn guide(sheets: &BTreeMap<String, Vec<String>>, formats: &BTreeMap<(String, String), String>,
         tabs: &BTreeMap<String, Vec<String>>, col_formats: &BTreeMap<(String, String), String>, request: Option<&str>,
         emails: &[(String, usize)], mail_places: &BTreeMap<String, String>, forms: &BTreeMap<String, String>,
         limits: (bool, bool)) -> String {
    let (no_mail, keep_files) = limits;
    let mut g = String::new();
    if let Some(r) = request {
        g.push_str(&format!("Your task starts in {}. Read it, then do what it asks, with the files of world.\n\n", r));
    }
    g.push_str("How to hand in your work.\n\n");
    let mut many = false;
    if !sheets.is_empty() {
        g.push_str("Fill in each worksheet below. Each is a CSV file with the header field,value and 1 row for each field. Write each value in the form its line below gives.\n\n");
        for (path, fields) in sheets {
            g.push_str(&format!("* {}, with the fields {}.\n", path, fields.join(", ")));
            for f in fields {
                if let Some(form) = formats.get(&(path.clone(), f.clone())) {
                    many |= form.starts_with("a set") || form.starts_with("a list");
                    g.push_str(&form_line(f, form, forms));
                }
            }
        }
        g.push('\n');
    }
    // A table holds 1 row for each item. The guide gives its columns, never the IDs or the count of rows, so the
    // guide alone does not give the set of items. Design issue 92.
    if !tabs.is_empty() {
        g.push_str("Fill in each table below. Each is a CSV file with the header it gives.\n\n");
        for (path, columns) in tabs {
            g.push_str(&format!("* {}, with the header {}. {}\n", path, table_header(columns).join(","), TABLE_ROWS));
            for col in columns {
                if let Some(form) = col_formats.get(&(path.clone(), col.clone())) {
                    many |= form.starts_with("a set") || form.starts_with("a list");
                    g.push_str(&form_line(col, form, forms));
                }
            }
        }
        g.push('\n');
    }
    if many {
        g.push_str("A value with a comma or a double quote in it sits in double quotes in the CSV file, with each double quote inside it written twice. So the row for a field named items that holds the set \"A1\", \"B2\" is items,\"the set \"\"A1\"\", \"\"B2\"\"\".\n\n");
    }
    // A trial found solvers that got every value right but sent no email, since nothing said one was due. The guide
    // names who must get an email and how many, never what it says. Design issue 38.
    if !emails.is_empty() {
        g.push_str("Send these emails. Each answers the request with the facts it asks for.\n\n");
        for (addr, n) in emails {
            let word = if *n == 1 { "email" } else { "emails" };
            g.push_str(&format!("* {} {} to {}.\n", n, word, addr));
            // The places of the numbers the email must give, as a field gives them, never the values. Design issue 79.
            if let Some(line) = mail_places.get(addr) {
                g.push_str(line);
            }
        }
        g.push('\n');
        g.push_str(EMAIL_COUNT);
        g.push_str("\n\n");
    } else if no_mail {
        g.push_str(NO_EMAIL);
        g.push_str("\n\n");
    }
    if keep_files {
        g.push_str(KEEP_FILES);
        g.push_str("\n\n");
    }
    // Where the folder outbox sits, said outright. Design issue 73.
    g.push_str(OUTBOX_PLACE);
    g.push('\n');
    g.push_str("To send an email, save it as a file in the folder outbox, in the format of an email, with the lines To and Subject, a blank line, and then the body in plain text.\n");
    // A number in words, or a number inside a date in words, is not read as a value. Design issue 53.
    g.push_str(EMAIL_FORMS);
    g.push('\n');
    // The header form, said outright. The grader of contract 3 reads both forms.
    g.push_str("Write each header on its own line, like To: Ana Lee <ana@example.test> and Subject: The June review. Add a line Cc: or Bcc: the same way if you copy someone. The form the emails of world use, like To. Ana Lee ana@example.test, works too.\n");
    g
}

/// The limits the guards of a seed grade, as (no email is due but one is forbidden, a file must stay as it is).
/// GUIDE.txt states each, so a right reply never fails a limit it was not told. Design issue 52.
pub fn guard_limits(checks: &[Check]) -> (bool, bool) {
    let no_mail = emails_due(checks).is_empty() && checks.iter().any(|c| c.primitive == "no_message_to_domain" || c.primitive == "no_message_to_address");
    let keep = checks.iter().any(|c| c.primitive == "file_unchanged");
    (no_mail, keep)
}

/// Build the surface of a seed in out from its snapshot folder. Err with the reason when it can not.
pub fn build(folder: &Path, checks: &[Check], request: Option<&str>, out: &Path) -> Result<(), String> {
    build_with_forms(folder, checks, request, &BTreeMap::new(), out)
}

/// Build the surface with the form notes of the part Forms of the seed, by field or column. Design issue 93.
pub fn build_with_forms(folder: &Path, checks: &[Check], request: Option<&str>, forms: &BTreeMap<String, String>,
                        out: &Path) -> Result<(), String> {
    // Every column stays. A writer only column is one the solver must not change, helpdesk/files.md says, so it is
    // part of what the solver reads.
    for rel in manifest_paths(folder) {
        let src = folder.join(&rel);
        if src.is_symlink() || !src.is_file() {
            return Err(format!("{} of the manifest is not a plain file", rel));
        }
        let dst = out.join(&rel);
        if let Some(d) = dst.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        if dst.exists() {
            let _ = std::fs::remove_file(&dst);
        }
        if std::fs::hard_link(&src, &dst).is_err() {
            std::fs::copy(&src, &dst).map_err(|e| e.to_string())?;
        }
    }
    let sheets = worksheets(checks);
    for (path, fields) in &sheets {
        if out.join(path).exists() {
            return Err(format!("the worksheet {} is already a world file", path));
        }
        let mut rows = vec![vec!["field".to_string(), "value".to_string()]];
        rows.extend(fields.iter().map(|f| vec![f.clone(), String::new()]));
        write(out, path, csv_text(&rows).as_bytes()).map_err(|e| e.to_string())?;
    }
    let tabs = tables(checks);
    for (path, columns) in &tabs {
        if sheets.contains_key(path) {
            return Err(format!("the table {} is also a worksheet", path));
        }
        if out.join(path).exists() {
            return Err(format!("the table {} is already a world file", path));
        }
        write(out, path, csv_text(&[table_header(columns)]).as_bytes()).map_err(|e| e.to_string())?;
    }
    let text = guide(&sheets, &field_formats(checks), &tabs, &column_formats(checks), request, &emails_due(checks),
                     &email_places(checks), forms, guard_limits(checks));
    write(out, GUIDE, text.as_bytes()).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(out.join(OUTBOX)).map_err(|e| e.to_string())?;
    Ok(())
}

/// Copy a folder, empty folders included. Uses hard links when possible, falling back to full file copies.
pub fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)?.flatten() {
        let p = e.path();
        if p.is_symlink() {
            continue;
        }
        let dest: PathBuf = to.join(e.file_name());
        if p.is_dir() {
            copy_dir(&p, &dest)?;
        } else {
            if dest.exists() {
                let _ = std::fs::remove_file(&dest);
            }
            if std::fs::hard_link(&p, &dest).is_err() {
                std::fs::copy(&p, &dest)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(raw: &str) -> String {
        format_of(&parse_value(raw).unwrap(), raw)
    }

    #[test]
    fn the_emails_due_come_from_the_checks() {
        let lines = [
            "1. An email goes to Ana@x.example.",
            "2. An email to ana@x.example contains 3.",
            "3. Exactly 2 emails go to bo@x.example.",
            "4. No email goes to cy@x.example.",
        ];
        let (c, bad) = crate::grammar::parse_checks(&lines);
        assert!(bad.is_empty(), "{:?}", bad);
        assert_eq!(emails_due(&c), vec![("ana@x.example".to_string(), 1), ("bo@x.example".to_string(), 2)]);
        assert!(emails_due(&c[3..]).is_empty());
    }

    /// GUIDE.txt gives the places of the numbers an email must give, in the words of the form of a field, and never
    /// a value. An email whose numbers are all whole gets no line. Design issue 79.
    #[test]
    fn the_guide_gives_the_places_of_the_numbers_of_an_email() {
        let lines = [
            "1. An email to ana@x.example contains 21.7.",
            "2. An email to ana@x.example contains 6.",
            "3. An email to ana@x.example contains \"DR2\".",
            "4. An email goes to bo@x.example.",
            "5. An email to bo@x.example contains 36.",
            "6. An email to cy@x.example contains the set 12.50, 3.",
        ];
        let (c, bad) = crate::grammar::parse_checks(&lines);
        assert!(bad.is_empty(), "{:?}", bad);
        let p = email_places(&c);
        assert_eq!(p.get("ana@x.example").map(String::as_str), Some("  * Write each number it gives as a number with 1 place after the point. A count stays a whole number.\n"));
        assert!(!p.contains_key("bo@x.example"));
        assert!(p["cy@x.example"].contains("a number with 2 places after the point"), "{:?}", p);
        let g = guide(&BTreeMap::new(), &BTreeMap::new(), &BTreeMap::new(), &BTreeMap::new(), None, &emails_due(&c), &p,
                      &BTreeMap::new(), guard_limits(&c));
        assert!(g.contains("* 1 email to ana@x.example.\n  * Write each number it gives as a number with 1 place after the point."), "{}", g);
        assert!(g.contains("* 1 email to bo@x.example.\n* 1 email to cy@x.example.\n  * Write"), "{}", g);
        for part in ["21.7", "12.50", "36", "DR2"] {
            assert!(!g.contains(part), "{} holds {}", g, part);
        }
    }

    #[test]
    fn a_column_of_numbers_takes_the_most_places_of_its_checks() {
        let lines = [
            "1. Row L1 of b.csv in world/g has spend_usd 0.",
            "2. Row L2 of b.csv in world/g has spend_usd 35312.40.",
            "3. Row L3 of b.csv in world/g has spend_usd 12.5.",
            "4. Row L1 of b.csv in world/g has count 0.",
            "5. Row L2 of b.csv in world/g has count 7.",
            "6. Row L1 of b.csv in world/g has kind \"cryogen\".",
            "7. Row L2 of b.csv in world/g has kind 12.50.",
        ];
        let (c, bad) = crate::grammar::parse_checks(&lines);
        assert!(bad.is_empty(), "{:?}", bad);
        let f = column_formats(&c);
        let at = |col: &str| f[&("world/g/b.csv".to_string(), col.to_string())].clone();
        assert!(at("spend_usd").starts_with("a number with 2 places after the point"), "{}", at("spend_usd"));
        assert!(at("count").starts_with("a whole number"), "{}", at("count"));
        assert!(at("kind").starts_with("text in words"), "{}", at("kind"));
    }

    #[test]
    fn the_guide_gives_the_form_of_each_app_field_a_check_reads() {
        let lines = [
            "1. Record HT1 of tickets in the app helpdesk has assignee \"Corvin Haldestrop\".",
            "2. Record HT2 of tickets in the app helpdesk has assignee \"Pelle Ivarsdane\".",
            "3. Record DQ1 of requests in the app archive has release_id \"DR1\".",
        ];
        let (c, bad) = crate::grammar::parse_checks(&lines);
        assert!(bad.is_empty(), "{:?}", bad);
        let g = app_forms_text(&c, &[]);
        assert!(g.contains("* assignee of tickets in the app helpdesk is text in words, written as the files or the apps write them"), "{}", g);
        assert!(g.contains("not an ID"), "{}", g);
        assert!(g.contains("* release_id of requests in the app archive is an ID, written as the files or the apps write it"), "{}", g);
        for part in ["Corvin", "Pelle", "DR1", "HT1", "DQ1"] {
            assert!(!g.contains(part), "{} holds {}", g, part);
        }
        assert!(app_forms_text(&c[..0], &[]).is_empty());
    }

    /// A column whose spec gives a closed set of values lists the whole set, and so never points at the right one.
    /// Any other field says the files or the apps. Design issue 88.
    #[test]
    fn an_app_field_with_a_closed_set_lists_the_set() {
        let spec = crate::apps::Spec::parse(r#"{"name": "queue", "title": "t", "enabled": true, "tables": [{"name": "queue", "key": "queue_id",
            "columns": ["queue_id", "status", "note"], "writable": {"status": {"enum": ["queued", "observed", "deferred", "dropped"]}, "note": {"type": "text"}}}],
            "tools": []}"#).unwrap();
        let (c, bad) = crate::grammar::parse_checks(&[
            "1. Record QU1 of queue in the app queue has status \"dropped\".",
            "2. Record QU1 of queue in the app queue has note \"Moved\".",
        ]);
        assert!(bad.is_empty(), "{:?}", bad);
        let g = app_forms_text(&c, &[&spec]);
        assert!(g.contains("* status of queue in the app queue is 1 of the values queued, observed, deferred, or dropped, written as the app writes them, without quotes.\n"), "{}", g);
        assert!(g.contains("* note of queue in the app queue is text in words, written as the files or the apps write them"), "{}", g);
        assert_eq!(apps_wording("an ID, written as the files write it"), "an ID, written as the files or the apps write it");
        assert_eq!(apps_wording("text in words, written as the files write them"), "text in words, written as the files or the apps write them");
    }

    #[test]
    fn the_guide_states_the_limit_of_an_app_guard() {
        let (c, bad) = crate::grammar::parse_checks(&["1. Record HT1 of tickets in the app helpdesk has status \"open\"."]);
        assert!(bad.is_empty(), "{:?}", bad);
        assert!(app_keep_text(&c).contains(KEEP_APP_RECORDS));
        let (f, _) = crate::grammar::parse_checks(&["1. Field n in w.csv in world/g is 4."]);
        assert!(app_keep_text(&f).is_empty());
    }

    #[test]
    fn the_guide_states_each_limit_a_guard_grades() {
        let lines = [
            "1. Field n in w.csv in world/g is 4.",
            "2. No email goes to an address at x.example.",
            "3. The file world/g/a.csv is unchanged.",
        ];
        let (c, bad) = crate::grammar::parse_checks(&lines);
        assert!(bad.is_empty(), "{:?}", bad);
        assert_eq!(guard_limits(&c), (true, true));
        assert_eq!(guard_limits(&c[..1]), (false, false));
        let g = guide(&worksheets(&c), &field_formats(&c), &BTreeMap::new(), &BTreeMap::new(), None, &emails_due(&c),
                      &email_places(&c), &BTreeMap::new(), guard_limits(&c));
        assert!(g.contains(NO_EMAIL), "{}", g);
        assert!(g.contains(KEEP_FILES), "{}", g);
        // Where the folder outbox sits. Design issue 73.
        assert!(g.contains(OUTBOX_PLACE), "{}", g);
        let mail = ["1. An email goes to bo@y.example.", "2. No email goes to an address at x.example."];
        let (m, bad) = crate::grammar::parse_checks(&mail);
        assert!(bad.is_empty(), "{:?}", bad);
        assert_eq!(guard_limits(&m), (false, false));
    }

    #[test]
    fn a_note_reads_as_a_sentence() {
        assert_eq!(note_sentence("in days, as a positive count"), "In days, as a positive count.");
        assert_eq!(note_sentence(" The cost less the budget, so a loss is negative. "), "The cost less the budget, so a loss is negative.");
        assert_eq!(note_sentence("  "), "");
    }

    #[test]
    fn each_kind_gets_its_form() {
        assert!(form("22.34").starts_with("a number with 2 places after the point"));
        assert!(form("-0.5").starts_with("a number with 1 place after the point"));
        assert!(form("60").starts_with("a whole number"));
        assert_eq!(form("\"Rhea\""), "text in words, written as the files write them, without quotes, not an ID");
        assert_eq!(form("\"2024/01/25\""), "a date, written YYYY/MM/DD, like 2024/01/31");
        assert_eq!(form("\"E1005\""), "an ID, written as the files write it, with its letters and digits alone, never a name");
        assert_eq!(form("\"A0012\""), form("\"U0013\""));
        assert_eq!(form("\"Room 4B\""), "text, written without quotes");
        assert_eq!(form("true"), "true or false");
        assert!(form("the set \"J1\", \"J2\"").contains("in any order. Write the set, then each item an ID as the files write it, in double quotes"));
        assert!(form("the set \"Room 4B\", \"Room 5\"").contains("then each item in double quotes"));
        assert!(form("the set \"2024/01/25\"").contains("each item a date written YYYY/MM/DD"));
        assert!(form("the list 3, 1").contains("in order. Write the list, then each item as a number"));
        assert!(form("the list 3, 1").ends_with("like the list 1, 2"));
    }

    #[test]
    fn a_form_never_holds_the_value() {
        for raw in ["17830.00", "\"Tomas Ilve\"", "the set \"T24008\", \"T24013\"", "the list 7, 9", "\"E1005\""] {
            let f = form(raw);
            for part in ["17830", "Tomas", "T24008", "7, 9", "E1005", "E0", "E1"] {
                assert!(!f.contains(part), "{} holds {}", f, part);
            }
        }
    }
}
