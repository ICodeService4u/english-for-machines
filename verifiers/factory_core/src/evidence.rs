//! The evidence claims of a review. scripts/aqc/CONTRACT.md, the part Evidence, is the authority, and
//! scripts/aqc/evidence.py is the reference reader. A claim holds or does not, on the files of the surface of a task.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::dec::Dec;
use crate::draw::mentions_old;
use crate::grammar::{parse_value, value_pattern, Value, FIELD, KEY, NUMBER};
use crate::re::Regex;
use crate::working::{csv_rows, read_cell};

const PATH: &str = r"[A-Za-z0-9_][A-Za-z0-9_./\-]*";

/// A claim that matched exactly 1 form, with its named parts.
#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    pub form: &'static str,
    pub parts: BTreeMap<String, String>,
}

fn forms() -> &'static Vec<(&'static str, Regex)> {
    static FORMS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    FORMS.get_or_init(|| {
        let mk = |p: String| Regex::new(&format!("^{}$", p)).expect("a claim form");
        vec![
            ("file_line", mk(format!(r#"File (?P<path>{}) line (?P<n>[0-9]+) holds "(?P<text>[^"\\]*)"\."#, PATH))),
            ("row", mk(format!(r"Row (?P<key>{}) of (?P<path>{}) has (?P<column>{}) (?P<value>{})\.", KEY, PATH, FIELD, value_pattern()))),
            ("differs", mk(format!(r"(?P<a>{}) in (?P<pa>{}) differs from (?P<b>{}) in (?P<pb>{})\.", NUMBER, PATH, NUMBER, PATH))),
            ("term", mk(format!(r#""(?P<term>[^"\\]*)" is on the surface at (?P<path>{}) line (?P<n>[0-9]+)\."#, PATH))),
        ]
    })
}

/// The claim a sentence makes, when it matches exactly 1 form.
pub fn parse_claim(text: &str) -> Option<Claim> {
    let c: Vec<char> = text.chars().collect();
    let found: Vec<Claim> = forms().iter().filter_map(|(name, re)| re.match_whole(&c).map(|m| Claim { form: name, parts: m.named() })).collect();
    if found.len() == 1 {
        found.into_iter().next()
    } else {
        None
    }
}

fn line_of(files: &dyn Fn(&str) -> Option<String>, path: &str, n: &str) -> Option<String> {
    let text = files(path)?;
    let n: usize = n.parse().ok()?;
    let lines: Vec<&str> = text.split('\n').collect();
    (1..=lines.len()).contains(&n).then(|| lines[n - 1].to_string())
}

/// True when a file states the number. A CSV file states it in a cell, any other file in a written form.
pub fn states(path: &str, text: &str, value: &str) -> bool {
    if path.ends_with(".csv") {
        let Some(want) = Dec::parse(value) else { return false };
        return csv_rows(text).iter().flatten().any(|cell| Dec::parse(cell.replace(',', "").trim()).is_some_and(|d| d.eq_value(&want)));
    }
    mentions_old(text, value)
}

/// True when the claim holds on the files the reader gives.
pub fn holds(claim: &Claim, files: &dyn Fn(&str) -> Option<String>) -> bool {
    let p = |k: &str| claim.parts.get(k).cloned().unwrap_or_default();
    match claim.form {
        "file_line" => line_of(files, &p("path"), &p("n")).is_some_and(|l| l.contains(&p("text"))),
        "term" => line_of(files, &p("path"), &p("n")).is_some_and(|l| l.to_lowercase().contains(&p("term").to_lowercase())),
        "differs" => {
            let (Some(ta), Some(tb)) = (files(&p("pa")), files(&p("pb"))) else { return false };
            let (Some(a), Some(b)) = (Dec::parse(&p("a")), Dec::parse(&p("b"))) else { return false };
            !a.eq_value(&b) && states(&p("pa"), &ta, &p("a")) && states(&p("pb"), &tb, &p("b"))
        }
        "row" => match (parse_value(&p("value")), read_cell(files, &p("path"), &p("key"), &p("column"))) {
            (Some(Value::Number(want)), Ok(got)) => want.eq_value(&got),
            _ => false,
        },
        _ => false,
    }
}

/// The text of a claim of the form file_line on a line, cut before its first double quote or backslash.
pub fn file_line(path: &str, n: usize, line: &str) -> String {
    let text: String = line.chars().take_while(|c| *c != '"' && *c != '\\' && *c != '\r').collect();
    format!("File {} line {} holds \"{}\".", path, n, text)
}
