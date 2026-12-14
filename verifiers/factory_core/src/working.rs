//! The working table of a seed. scripts/aqc/CONTRACT.md, the part The working table. Each step works out 1 value
//! from the files or from earlier steps, as scripts/aqc/working.py does.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::dec::Dec;
use crate::re::Regex;

#[derive(Clone, Debug)]
pub struct Step {
    pub name: String,
    pub op: String,
    pub inputs: String,
    pub value: String,
}

/// The ops, with the least and the most inputs each takes. None is no limit.
const OPS: [(&str, usize, Option<usize>); 14] = [
    ("read", 1, Some(1)),
    ("quote", 1, Some(1)),
    ("add", 2, Some(2)),
    ("subtract", 2, Some(2)),
    ("multiply", 2, Some(2)),
    ("divide", 2, Some(2)),
    ("sum", 2, None),
    ("mean", 2, None),
    ("percent_change", 2, Some(2)),
    ("round", 2, Some(2)),
    ("count", 1, Some(1)),
    ("days", 2, Some(2)),
    ("minutes", 2, Some(2)),
    ("clock", 1, Some(1)),
];

/// The ops that start a value from the files. Each names the world files it reads in its own inputs.
pub const SOURCE_OPS: [&str; 6] = ["read", "quote", "count", "days", "minutes", "clock"];

struct Pats {
    read: Regex,
    quote: Regex,
    count: Regex,
    column: Regex,
    date_cell: Regex,
    step: Regex,
    num: Regex,
    places: Regex,
}

fn pats() -> &'static Pats {
    static P: OnceLock<Pats> = OnceLock::new();
    P.get_or_init(|| Pats {
        read: Regex::new(r"^(?P<path>(?:world|app)/[A-Za-z0-9_][A-Za-z0-9_./\-]*) row (?P<key>[^ ]+(?: [^ ]+)*?) column (?P<column>[A-Za-z_][A-Za-z0-9_]*)$")
            .expect("read"),
        quote: Regex::new(r#"^(?P<path>(?:world|app)/[A-Za-z0-9_][A-Za-z0-9_./\-]*) "(?P<sentence>[^"]+)"$"#).expect("quote"),
        count: Regex::new(r"^(?P<path>(?:world|app)/[A-Za-z0-9_][A-Za-z0-9_./\-]*) where (?P<conds>.+)$").expect("count"),
        column: Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").expect("column"),
        date_cell: Regex::new(r"^(?P<y>[0-9]{4})/(?P<m>[0-9]{2})/(?P<d>[0-9]{2})(?: (?P<h>[0-9]{2}):(?P<n>[0-9]{2}))?$").expect("date cell"),
        step: Regex::new(r"^S[0-9]+$").expect("step"),
        num: Regex::new(r"(?<![A-Za-z0-9_.])-?[0-9]+(?:\.[0-9]+)?(?![A-Za-z0-9_])").expect("num"),
        places: Regex::new(r"^[0-9]+$").expect("places"),
    })
}

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn is_step(text: &str) -> bool {
    pats().step.match_whole(&chars(text)).is_some()
}

/// The count of places a written number has.
pub fn written_places(text: &str) -> i64 {
    Dec::places_of(text)
}

/// True when the worked value, rounded half up to the places written, equals the written value.
pub fn matches(worked: &Dec, written: &str) -> bool {
    match Dec::parse(written) {
        Some(w) => worked.round_half_up(written_places(written)).eq_value(&w),
        None => false,
    }
}

/// The steps of the rows of a Working table, each a list of 4 cells.
pub fn parse_table(rows: &[Vec<String>]) -> Result<Vec<Step>, String> {
    rows.iter()
        .map(|cells| {
            if cells.len() < 4 {
                return Err(format!("a row has {} cells, not 4", cells.len()));
            }
            Ok(Step { name: cells[0].clone(), op: cells[1].clone(), inputs: cells[2].clone(), value: cells[3].clone() })
        })
        .collect()
}

/// Inputs separated by a comma and a space, outside quotes, each trimmed.
pub fn split_inputs(text: &str) -> Vec<String> {
    let c: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut i = 0;
    while i < c.len() {
        if c[i] == '"' {
            quoted = !quoted;
        }
        if !quoted && c[i] == ',' && c.get(i + 1) == Some(&' ') {
            out.push(cur.trim().to_string());
            cur.clear();
            i += 2;
            continue;
        }
        cur.push(c[i]);
        i += 1;
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

/// The CSV rows of a text, as Python's csv module reads them with its default dialect.
pub fn csv_rows(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut at_start = true;
    let mut any = false;
    let c: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        any = true;
        if quoted {
            if ch == '"' {
                if c.get(i + 1) == Some(&'"') {
                    cell.push('"');
                    i += 1;
                } else {
                    quoted = false;
                }
            } else {
                cell.push(ch);
            }
        } else if ch == '"' && at_start {
            quoted = true;
            at_start = false;
        } else if ch == ',' {
            row.push(std::mem::take(&mut cell));
            at_start = true;
        } else if ch == '\n' || ch == '\r' {
            if ch == '\r' && c.get(i + 1) == Some(&'\n') {
                i += 1;
            }
            row.push(std::mem::take(&mut cell));
            rows.push(std::mem::take(&mut row));
            at_start = true;
            any = false;
        } else {
            cell.push(ch);
            at_start = false;
        }
        i += 1;
    }
    if any || !row.is_empty() || !cell.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

fn number_in(text: &str) -> Result<Dec, String> {
    let c = chars(text);
    let found = pats().num.find_all(&c);
    if found.len() != 1 {
        return Err(format!("the quoted sentence must hold exactly 1 number, and it holds {}", found.len()));
    }
    Dec::parse(&found[0].as_string()).ok_or_else(|| "the quoted number can not be read".to_string())
}

/// The text of the cell of the 1 row whose first cell is key, in the column named column.
pub fn cell_text(files: &dyn Fn(&str) -> Option<String>, path: &str, key: &str, column: &str) -> Result<String, String> {
    let text = files(path).ok_or_else(|| format!("{} is not in the snapshot", path))?;
    let rows = csv_rows(&text);
    let header = rows.first().ok_or_else(|| format!("{} is empty", path))?;
    let col = header.iter().position(|h| h == column).ok_or_else(|| format!("{} has no column {}", path, column))?;
    let hits: Vec<&Vec<String>> = rows[1..].iter().filter(|r| !r.is_empty() && r[0] == key).collect();
    if hits.len() != 1 {
        return Err(format!("{} holds {} rows with the key {}, not 1", path, hits.len(), key));
    }
    Ok(hits[0].get(col).cloned().unwrap_or_default())
}

pub fn read_cell(files: &dyn Fn(&str) -> Option<String>, path: &str, key: &str, column: &str) -> Result<Dec, String> {
    let cell = cell_text(files, path, key, column)?;
    Dec::parse(&cell.replace(',', "").trim().to_string())
        .ok_or_else(|| format!("the cell {} of row {} in {} is not a number", column, key, path))
}

/// A condition of a count. The column, whether it says is not, and the value.
pub type Condition = (String, bool, String);

/// The conditions of COLUMN is "VALUE" and COLUMN is not "VALUE". None when the text is not that form. A value is any
/// characters but a double quote, and may be empty.
pub fn parse_conditions(text: &str) -> Option<Vec<Condition>> {
    let mut out = Vec::new();
    let mut i = 0;
    loop {
        let j = text[i..].find(" is ")? + i;
        let column = &text[i..j];
        pats().column.match_whole(&chars(column))?;
        i = j + 4;
        let negated = text[i..].starts_with("not ");
        if negated {
            i += 4;
        }
        if !text[i..].starts_with('"') {
            return None;
        }
        let end = text[i + 1..].find('"')? + i + 1;
        out.push((column.to_string(), negated, text[i + 1..end].to_string()));
        i = end + 1;
        if i == text.len() {
            return Some(out);
        }
        if !text[i..].starts_with(" and ") {
            return None;
        }
        i += 5;
    }
}

/// The count of data rows of a CSV file whose cells meet every condition. A blank line is not a row.
pub fn count_rows(files: &dyn Fn(&str) -> Option<String>, path: &str, conds: &[Condition]) -> Result<Dec, String> {
    let text = files(path).ok_or_else(|| format!("{} is not in the snapshot", path))?;
    let rows = csv_rows(&text);
    let header = rows.first().ok_or_else(|| format!("{} is empty", path))?;
    let mut cols = Vec::new();
    for (column, negated, value) in conds {
        let i = header.iter().position(|h| h == column).ok_or_else(|| format!("{} has no column {}", path, column))?;
        cols.push((i, *negated, value));
    }
    let n = rows[1..]
        .iter()
        .filter(|r| !r.is_empty())
        .filter(|r| cols.iter().all(|(i, negated, value)| (r.get(*i).map(String::as_str).unwrap_or("") == value.as_str()) != *negated))
        .count();
    Ok(Dec::from_u64(n as u64))
}

/// A whole number as a decimal, as Python's Decimal of an int gives it.
fn dec_of(n: i64) -> Dec {
    if n < 0 {
        Dec::parse(&n.to_string()).expect("a whole number")
    } else {
        Dec::from_u64(n as u64)
    }
}

/// The day number of a date, the count of days from 0001/01/01, which is day 1, as Python's toordinal gives it.
/// None when the date is not real.
pub fn day_number(y: i64, m: i64, d: i64) -> Option<i64> {
    let leap = |y: i64| (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let lengths = [31, if leap(y) { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1..=9999).contains(&y) || !(1..=12).contains(&m) || d < 1 || d > lengths[(m - 1) as usize] {
        return None;
    }
    let before = y - 1;
    let mut n = before * 365 + before / 4 - before / 100 + before / 400;
    n += lengths[..(m - 1) as usize].iter().sum::<i64>();
    Some(n + d)
}

/// The day number and the minute of the day of the date or time cell a read names. A date cell is YYYY/MM/DD. A time
/// cell is YYYY/MM/DD HH:MM. with_time needs a time cell. Without it, a time cell gives its date.
fn moment(files: &dyn Fn(&str) -> Option<String>, text: &str, with_time: bool) -> Result<(i64, i64), String> {
    let p = pats();
    let tc = chars(text);
    let m = p.read.match_whole(&tc).ok_or_else(|| format!("the input {} is not a read, world/PATH row KEY column NAME", text))?;
    let (path, key, column) = (m.name("path").unwrap_or_default(), m.name("key").unwrap_or_default(), m.name("column").unwrap_or_default());
    let cell = cell_text(files, &path, &key, &column)?;
    let cell = cell.trim();
    let what = if with_time { "a time, YYYY/MM/DD HH:MM" } else { "a date, YYYY/MM/DD" };
    let c = chars(cell);
    let d = p.date_cell.match_whole(&c);
    let d = match d {
        Some(d) if !with_time || d.name("h").is_some() => d,
        _ => return Err(format!("the cell {} of row {} in {} is not {}", column, key, path, what)),
    };
    let num = |g: &str| d.name(g).and_then(|v| v.parse::<i64>().ok());
    let day = day_number(num("y").unwrap_or(0), num("m").unwrap_or(0), num("d").unwrap_or(0))
        .ok_or_else(|| format!("the cell {} of row {} in {} is not a real date", column, key, path))?;
    let mut minute = 0;
    if let (Some(h), Some(n)) = (num("h"), num("n")) {
        if h > 23 || n > 59 {
            return Err(format!("the cell {} of row {} in {} is not a real time", column, key, path));
        }
        minute = h * 60 + n;
    }
    Ok((day, minute))
}

fn input_value(text: &str, vals: &BTreeMap<String, Dec>, files: &dyn Fn(&str) -> Option<String>) -> Result<Dec, String> {
    let c = chars(text);
    if is_step(text) {
        return vals.get(text).cloned().ok_or_else(|| format!("the input {} is not an earlier step", text));
    }
    if let Some(m) = pats().read.match_whole(&c) {
        return read_cell(files, &m.name("path").unwrap_or_default(), &m.name("key").unwrap_or_default(),
                         &m.name("column").unwrap_or_default());
    }
    if let Some(m) = pats().quote.match_whole(&c) {
        let path = m.name("path").unwrap_or_default();
        let body = files(&path).ok_or_else(|| format!("{} is not in the snapshot", path))?;
        let sentence = m.name("sentence").unwrap_or_default();
        if !body.contains(&sentence) {
            return Err(format!("the quoted sentence is not in {} word for word", path));
        }
        return number_in(&sentence);
    }
    Err(format!("the input {} is not a step, a read, or a quote", text))
}

fn run_op(s: &Step, raw: &str, vals: &BTreeMap<String, Dec>, files: &dyn Fn(&str) -> Option<String>) -> Result<Dec, String> {
    let (_, lo, hi) = OPS.iter().find(|(n, _, _)| *n == s.op).copied().expect("a known op");
    let items = if matches!(s.op.as_str(), "read" | "quote" | "count") { vec![raw.trim().to_string()] } else { split_inputs(raw) };
    if items.len() < lo || hi.map_or(false, |h| items.len() > h) {
        let takes = if Some(lo) == hi { lo.to_string() } else { format!("{} or more", lo) };
        return Err(format!("step {} has {} inputs, but {} takes {}", s.name, items.len(), s.op, takes));
    }
    let p = pats();
    match s.op.as_str() {
        "read" => {
            if p.read.match_whole(&chars(&items[0])).is_none() {
                return Err(format!("step {} is a read, so its input is world/PATH row KEY column NAME", s.name));
            }
            input_value(&items[0], vals, files)
        }
        "quote" => {
            if p.quote.match_whole(&chars(&items[0])).is_none() {
                return Err(format!("step {} is a quote, so its input is world/PATH \"sentence\"", s.name));
            }
            input_value(&items[0], vals, files)
        }
        "count" => {
            let c = chars(&items[0]);
            let m = p.count.match_whole(&c);
            let conds = m.as_ref().and_then(|m| parse_conditions(&m.name("conds").unwrap_or_default()));
            match (m, conds) {
                (Some(m), Some(conds)) => count_rows(files, &m.name("path").unwrap_or_default(), &conds),
                _ => Err(format!("step {} is a count, so its input is world/PATH where COLUMN is \"VALUE\", with more conditions joined by and", s.name)),
            }
        }
        "days" | "minutes" => {
            let with_time = s.op == "minutes";
            let (d1, m1) = moment(files, &items[0], with_time)?;
            let (d2, m2) = moment(files, &items[1], with_time)?;
            Ok(dec_of(if with_time { (d2 - d1) * 1440 + (m2 - m1) } else { d2 - d1 }))
        }
        "clock" => {
            // The hour times 100 plus the minute of 1 time cell, so 01:52 is 152.
            let (_, minute) = moment(files, &items[0], true)?;
            Ok(dec_of(minute / 60 * 100 + minute % 60))
        }
        "round" => {
            if p.places.match_whole(&chars(&items[1])).is_none() {
                return Err(format!("step {} rounds to a count of places, a whole number", s.name));
            }
            let places: i64 = items[1].parse().map_err(|_| "a count of places is too big".to_string())?;
            Ok(input_value(&items[0], vals, files)?.round_half_up(places))
        }
        op => {
            let xs: Vec<Dec> = items.iter().map(|x| input_value(x, vals, files)).collect::<Result<_, _>>()?;
            match op {
                "add" => Ok(xs[0].add(&xs[1])),
                "subtract" => Ok(xs[0].sub(&xs[1])),
                "multiply" => Ok(xs[0].mul(&xs[1])),
                "divide" => xs[0].div(&xs[1]).ok_or_else(|| format!("step {} divides by 0", s.name)),
                "sum" => Ok(xs.iter().fold(Dec::zero(), |a, x| a.add(x))),
                "mean" => {
                    let total = xs.iter().fold(Dec::zero(), |a, x| a.add(x));
                    total.div(&Dec::from_u64(xs.len() as u64)).ok_or_else(|| "a mean of nothing".to_string())
                }
                "percent_change" => {
                    if xs[0].is_zero() {
                        return Err(format!("step {} changes from 0", s.name));
                    }
                    let ratio = xs[1].div(&xs[0]).expect("a divisor that is not 0");
                    Ok(ratio.sub(&Dec::from_u64(1)).mul(&Dec::from_u64(100)))
                }
                _ => Err(format!("step {} has the unknown op {}", s.name, s.op)),
            }
        }
    }
}

/// The worked value of each step, by name. overrides maps a step name to an input text that replaces its own, for
/// the run of a trap.
pub fn evaluate(steps: &[Step], files: &dyn Fn(&str) -> Option<String>, overrides: &BTreeMap<String, String>)
                -> Result<BTreeMap<String, Dec>, String> {
    let mut vals = BTreeMap::new();
    for s in steps {
        if !is_step(&s.name) {
            return Err(format!("the step name {} must be S then digits", s.name));
        }
        if vals.contains_key(&s.name) {
            return Err(format!("the step {} is listed twice", s.name));
        }
        if !OPS.iter().any(|(n, _, _)| *n == s.op) {
            return Err(format!("step {} has the unknown op {}", s.name, s.op));
        }
        let raw = overrides.get(&s.name).cloned().unwrap_or_else(|| s.inputs.clone());
        let v = run_op(s, &raw, &vals, files)?;
        vals.insert(s.name.clone(), v);
    }
    Ok(vals)
}

/// The world path of a read, a quote, or a count.
pub fn input_path(item: &str) -> Option<String> {
    let p = pats();
    let c = chars(item);
    let m = p.read.match_whole(&c).or_else(|| p.quote.match_whole(&c)).or_else(|| p.count.match_whole(&c))?;
    m.name("path")
}

/// The world paths a step of a source op reads, in the order of its inputs. A step of any other op reads none.
pub fn step_paths(op: &str, inputs: &str) -> Vec<String> {
    if !SOURCE_OPS.contains(&op) {
        return Vec::new();
    }
    let items = if matches!(op, "read" | "quote" | "count") { vec![inputs.trim().to_string()] } else { split_inputs(inputs) };
    items.iter().filter_map(|i| input_path(i)).collect()
}

/// The world paths each step of a source op reads, by step name.
pub fn sources(steps: &[Step]) -> BTreeMap<String, Vec<String>> {
    steps.iter()
        .map(|s| (s.name.clone(), step_paths(&s.op, &s.inputs)))
        .filter(|(_, p)| !p.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICKETS: &str = "ticket_id,priority,status,opened_at,acked_at,due\n\
T1,P1,Met,2024/01/03 23:50,2024/01/04 00:05,2024/01/10\n\
T2,P1,Missed,2024/01/04 10:00,2024/01/04 10:40,2024/01/05\n\
T3,P2,Met,2024/02/28 08:00,2024/03/01 08:00,2024/03/02\n\
\n\
T4,P1,Met,2024/01/05 09:00,2024/01/05 09:12,2024/13/01\n\
T5,P3,Open, 2024/01/06 01:52 ,2024/01/06 24:10,2024/01/06 10:60\n";

    fn files(p: &str) -> Option<String> {
        (p == "world/lab/tickets.csv").then(|| TICKETS.to_string())
    }

    fn step(name: &str, op: &str, inputs: &str) -> Step {
        Step { name: name.into(), op: op.into(), inputs: inputs.into(), value: String::new() }
    }

    fn run(steps: &[Step]) -> Result<BTreeMap<String, String>, String> {
        evaluate(steps, &files, &BTreeMap::new()).map(|v| v.into_iter().map(|(k, d)| (k, d.to_sci())).collect())
    }

    fn one(op: &str, inputs: &str) -> Result<String, String> {
        run(&[step("S1", op, inputs)]).map(|v| v["S1"].clone())
    }

    #[test]
    fn count_counts_the_rows_that_meet_every_condition() {
        assert_eq!(one("count", r#"world/lab/tickets.csv where priority is "P1""#).unwrap(), "3");
        assert_eq!(one("count", r#"world/lab/tickets.csv where priority is "P1" and status is "Met""#).unwrap(), "2");
        assert_eq!(one("count", r#"world/lab/tickets.csv where priority is "P1" and status is not "Met""#).unwrap(), "1");
        assert_eq!(one("count", r#"world/lab/tickets.csv where priority is "P9""#).unwrap(), "0");
    }

    #[test]
    fn count_refuses_bad_syntax() {
        for bad in [
            "world/lab/tickets.csv where priority is P1",
            r#"world/lab/tickets.csv where priority is "P1" or status is "Met""#,
            r#"world/lab/tickets.csv where priority = "P1""#,
            "world/lab/tickets.csv",
            r#"world/lab/tickets.csv where "P1""#,
        ] {
            let err = one("count", bad).unwrap_err();
            assert!(err.contains("is a count"), "{} gave {}", bad, err);
        }
        assert!(one("count", r#"world/lab/tickets.csv where team is "A""#).unwrap_err().contains("has no column team"));
        // A count form is not an input of another op.
        assert!(one("add", r#"world/lab/tickets.csv where priority is "P1", S1"#).is_err());
    }

    #[test]
    fn days_and_minutes() {
        let t = "world/lab/tickets.csv";
        let r = |k: &str, c: &str| format!("{} row {} column {}", t, k, c);
        assert_eq!(one("days", &format!("{}, {}", r("T2", "due"), r("T1", "due"))).unwrap(), "5");
        assert_eq!(one("days", &format!("{}, {}", r("T1", "due"), r("T2", "due"))).unwrap(), "-5");
        // A time cell gives its date to days.
        assert_eq!(one("days", &format!("{}, {}", r("T3", "opened_at"), r("T3", "due"))).unwrap(), "3");
        // Across midnight, and across 2024/02/29.
        assert_eq!(one("minutes", &format!("{}, {}", r("T1", "opened_at"), r("T1", "acked_at"))).unwrap(), "15");
        assert_eq!(one("minutes", &format!("{}, {}", r("T3", "opened_at"), r("T3", "acked_at"))).unwrap(), "2880");
        assert_eq!(one("minutes", &format!("{}, {}", r("T2", "acked_at"), r("T2", "opened_at"))).unwrap(), "-40");
    }

    #[test]
    fn days_and_minutes_refuse_what_is_not_a_date_or_a_time() {
        let t = "world/lab/tickets.csv";
        let r = |k: &str, c: &str| format!("{} row {} column {}", t, k, c);
        assert!(one("minutes", &format!("{}, {}", r("T1", "due"), r("T2", "due"))).unwrap_err().contains("is not a time"));
        assert!(one("days", &format!("{}, {}", r("T1", "status"), r("T2", "due"))).unwrap_err().contains("is not a date"));
        assert!(one("days", &format!("{}, {}", r("T4", "due"), r("T2", "due"))).unwrap_err().contains("not a real date"));
        assert!(one("days", &r("T1", "due")).unwrap_err().contains("takes 2"));
        assert!(one("days", &format!("S1, {}", r("T1", "due"))).unwrap_err().contains("is not a read"));
    }

    #[test]
    fn clock() {
        let t = "world/lab/tickets.csv";
        let r = |k: &str, c: &str| format!("{} row {} column {}", t, k, c);
        assert_eq!(one("clock", &r("T5", "opened_at")).unwrap(), "152");
        assert_eq!(one("clock", &r("T1", "opened_at")).unwrap(), "2350");
        assert_eq!(one("clock", &r("T2", "acked_at")).unwrap(), "1040");
        assert_eq!(one("clock", &r("T3", "opened_at")).unwrap(), "800");
        assert_eq!(one("clock", &r("T1", "acked_at")).unwrap(), "5");
    }

    #[test]
    fn clock_refuses_what_is_not_a_time() {
        let t = "world/lab/tickets.csv";
        let r = |k: &str, c: &str| format!("{} row {} column {}", t, k, c);
        for (inputs, why) in [
            (r("T1", "due"), "is not a time"),
            (r("T1", "status"), "is not a time"),
            (r("T4", "due"), "is not a time"),
            (r("T5", "acked_at"), "not a real time"),
            (r("T5", "due"), "not a real time"),
            (format!("{}, {}", r("T1", "opened_at"), r("T1", "acked_at")), "takes 1"),
            ("S1".to_string(), "is not a read"),
            ("2350".to_string(), "is not a read"),
        ] {
            let err = one("clock", &inputs).unwrap_err();
            assert!(err.contains(why), "{} gave {}", inputs, err);
        }
        // A clock is not an input of another op.
        assert!(one("add", &format!("{}, {}", r("T1", "opened_at"), r("T1", "opened_at"))).is_err());
    }

    #[test]
    fn a_trap_on_a_clock_gives_a_read_of_another_time() {
        let t = "world/lab/tickets.csv";
        let steps = vec![
            step("S1", "clock", &format!("{t} row T1 column acked_at")),
            step("S2", "count", &format!(r#"{} where priority is "P1""#, t)),
            step("S3", "add", "S1, S2"),
        ];
        assert_eq!(run(&steps).unwrap()["S3"], "8");
        let over = BTreeMap::from([("S1".to_string(), format!("{t} row T5 column opened_at"))]);
        assert_eq!(evaluate(&steps, &files, &over).unwrap()["S3"].to_sci(), "155");
    }

    #[test]
    fn day_numbers_match_python() {
        assert_eq!(day_number(1, 1, 1), Some(1));
        // date(2024, 1, 3).toordinal() in Python.
        assert_eq!(day_number(2024, 1, 3), Some(738888));
        assert_eq!(day_number(2023, 2, 29), None);
        assert_eq!(day_number(2024, 2, 29).map(|n| n + 1), day_number(2024, 3, 1));
    }

    #[test]
    fn a_trap_replaces_the_inputs_of_a_new_op() {
        let t = "world/lab/tickets.csv";
        let steps = vec![
            step("S1", "count", &format!(r#"{} where priority is "P1" and status is "Met""#, t)),
            step("S2", "minutes", &format!("{t} row T1 column opened_at, {t} row T1 column acked_at")),
            step("S3", "add", "S1, S2"),
        ];
        assert_eq!(run(&steps).unwrap()["S3"], "17");
        let over = BTreeMap::from([("S1".to_string(), format!(r#"{} where priority is "P1""#, t))]);
        assert_eq!(evaluate(&steps, &files, &over).unwrap()["S3"].to_sci(), "18");
        let over = BTreeMap::from([("S2".to_string(), format!("{t} row T2 column opened_at, {t} row T2 column acked_at"))]);
        assert_eq!(evaluate(&steps, &files, &over).unwrap()["S3"].to_sci(), "42");
    }

    #[test]
    fn sources_name_every_file_a_source_step_reads() {
        let steps = vec![
            step("S1", "count", r#"world/a.csv where x is "world/b.csv""#),
            step("S2", "days", "world/c.csv row K column d, world/e.csv row K column d"),
            step("S3", "add", "S1, S2"),
            step("S4", "clock", "world/f.csv row K column t"),
        ];
        let s = sources(&steps);
        assert_eq!(s["S1"], vec!["world/a.csv".to_string()]);
        assert_eq!(s["S2"], vec!["world/c.csv".to_string(), "world/e.csv".to_string()]);
        assert!(!s.contains_key("S3"));
        assert_eq!(s["S4"], vec!["world/f.csv".to_string()]);
    }
}
