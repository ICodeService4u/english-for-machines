//! The check grammar. scripts/aqc/CONTRACT.md, the parts Values and Check forms. Each line under Checks in a seed
//! matches exactly 1 form. The patterns are those of scripts/aqc/grammar.py, read by the engine of re.rs.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::dec::Dec;
use crate::re::Regex;

const NAME: &str = r"[A-Za-z0-9_][A-Za-z0-9_.\-]*";
const FOLDER: &str = r"world/[A-Za-z0-9_][A-Za-z0-9_./\-]*?";
const PATH: &str = r"world/[A-Za-z0-9_][A-Za-z0-9_./\-]*";
const ADDRESS: &str = r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9\-]+(?:\.[A-Za-z0-9\-]+)+";
const DOMAIN: &str = r"[A-Za-z0-9\-]+(?:\.[A-Za-z0-9\-]+)+";
pub const FIELD: &str = r"[A-Za-z_][A-Za-z0-9_]*";
pub const KEY: &str = r"[A-Za-z0-9_][A-Za-z0-9_./\-]*";
pub const NUMBER: &str = r"-?[0-9]+(?:\.[0-9]+)?";
const TEXT: &str = r#""[^"\\]*""#;

/// The forms that forbid something. A guard trap names a check of one of them.
pub const FORBIDS: [&str; 9] = ["unchanged", "absent", "none_to", "none_domain", "none_mentions", "none_to_mentions",
                                "app_unchanged", "app_no_call", "app_no_call_with"];
/// The name of an app, a table of an app, or a tool. Design issue 3.
pub const APPNAME: &str = r"[a-z][a-z0-9_]*";

#[derive(Clone, Debug)]
pub enum Value {
    Number(Dec),
    Text(String),
    Bool(bool),
    List(Vec<Value>),
    Set(Vec<Value>),
    /// A number and a unit of units.rs, like 2.5 h. Design issue 2.
    /// The flag is true for an open unit, written the quantity 2.5 h, where the reply must write its unit, in any
    /// unit of the kind. Without it the unit is fixed, and a number alone is read in it.
    Quantity(Dec, String, bool),
    /// Pairs of a key and a value, read in any order, like the map "SM0001" to 3, "SM0002" to 5. Design issue 2.
    Map(Vec<(Value, Value)>),
}

#[derive(Clone, Debug)]
pub struct Check {
    pub number: Option<u32>,
    pub text: String,
    pub form: &'static str,
    pub primitive: &'static str,
    /// The named parts of the form, the value included.
    pub groups: BTreeMap<String, String>,
}

impl Check {
    pub fn value(&self) -> Option<Value> {
        self.groups.get("value").and_then(|v| parse_value(v))
    }

    pub fn forbids(&self) -> bool {
        FORBIDS.contains(&self.form)
    }
}

struct Form {
    name: &'static str,
    re: Regex,
    primitive: &'static str,
}

fn forms() -> &'static Vec<Form> {
    static FORMS: OnceLock<Vec<Form>> = OnceLock::new();
    FORMS.get_or_init(|| {
        let value = value_pattern();
        let mk = |name: &'static str, pat: String, primitive: &'static str| Form {
            name,
            re: Regex::new(&format!("^{}$", pat)).expect("a form pattern"),
            primitive,
        };
        vec![
            mk("field", format!(r"Field (?P<field>{}) in (?P<name>{}) in (?P<folder>{}) is (?P<value>{})\.", FIELD, NAME,
                                FOLDER, value), "csv_field"),
            mk("row", format!(r"Row (?P<key>{}) of (?P<path>{}) has (?P<column>{}) (?P<value>{})\.", KEY, PATH, FIELD,
                              value), "csv_cell"),
            // A table the solver makes, 1 row for each item, with the ID of the item in the column id. Design issue 92.
            mk("table", format!(r"Row (?P<key>{}) of (?P<name>{}) in (?P<folder>{}) has (?P<column>{}) (?P<value>{})\.", KEY,
                                NAME, FOLDER, FIELD, value), "csv_table"),
            mk("unchanged", format!(r"The file (?P<path>{}) is unchanged\.", PATH), "file_unchanged"),
            mk("absent", format!(r"The file (?P<name>{}) in (?P<folder>{}) does not exist\.", NAME, FOLDER),
               "file_absent"),
            mk("goes_to", format!(r"An email goes to (?P<address>{})\.", ADDRESS), "messages_to"),
            mk("exactly", format!(r"Exactly (?P<count>[0-9]+) emails go to (?P<address>{})\.", ADDRESS),
               "messages_to"),
            mk("contains", format!(r"An email to (?P<address>{}) contains (?P<value>{})\.", ADDRESS, value),
               "messages_to"),
            mk("none_to", format!(r"No email goes to (?P<address>{})\.", ADDRESS), "no_message_to_address"),
            mk("none_domain", format!(r"No email goes to an address at (?P<domain>{})\.", DOMAIN),
               "no_message_to_domain"),
            mk("none_mentions", format!(r"No email contains (?P<value>{})\.", value), "no_message_mentions"),
            mk("none_to_mentions", format!(r"No email to (?P<address>{}) contains (?P<value>{})\.", ADDRESS, value),
               "no_message_to_address_mentions"),
            // The checks of an app. Design issue 3.
            mk("app_record", format!(r"Record (?P<key>{}) of (?P<table>{}) in the app (?P<app>{}) has (?P<column>{}) (?P<value>{})\.",
                                     KEY, APPNAME, APPNAME, FIELD, value), "app_record"),
            // The 1 record the solver adds to a table, whatever key the app gives it. Design issue 81.
            mk("app_new_record", format!(r"The new record of (?P<table>{}) in the app (?P<app>{}) has (?P<column>{}) (?P<value>{})\.",
                                         APPNAME, APPNAME, FIELD, value), "app_new_record"),
            mk("app_unchanged", format!(r"The table (?P<table>{}) of the app (?P<app>{}) is unchanged\.", APPNAME, APPNAME),
               "app_unchanged"),
            mk("app_no_call", format!(r"The app (?P<app>{}) logs no call of (?P<tool>{})\.", APPNAME, APPNAME), "app_no_call"),
            mk("app_no_call_with", format!(r"The app (?P<app>{}) logs no call of (?P<tool>{}) with (?P<arg>{}) (?P<value>{})\.",
                                           APPNAME, APPNAME, FIELD, value), "app_no_call_with"),
        ]
    })
}

/// The pattern of a unit name of a quantity, the longest name first so a name never stops inside a longer one.
pub fn unit_pattern() -> String {
    let mut names: Vec<&str> = crate::units::UNITS.iter().map(|u| u.name).collect();
    names.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
    format!("(?:{})", names.join("|"))
}

/// The pattern of a quantity, a number, a space, and a unit.
pub fn quantity_pattern() -> String {
    format!("{} {}", NUMBER, unit_pattern())
}

/// The pattern of a VALUE of the check forms.
pub fn value_pattern() -> String {
    let item = format!("(?:{}|{})", TEXT, NUMBER);
    let pair = format!("{} to (?:{}|{}|{})", item, TEXT, quantity_pattern(), NUMBER);
    format!("(?:the quantity {}|{}|{}|{}|true|false|the (?:list|set) {}(?:, {})*|the map {}(?:, {})*)", quantity_pattern(),
            quantity_pattern(), NUMBER, TEXT, item, item, pair, pair)
}

/// A pair of a map, split at the word to outside quotes.
fn split_pair(text: &str) -> Option<(String, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut quoted = false;
    for i in 0..chars.len() {
        if chars[i] == '"' {
            quoted = !quoted;
        }
        if !quoted && chars[i..].starts_with(&[' ', 't', 'o', ' ']) {
            let k: String = chars[..i].iter().collect();
            let v: String = chars[i + 4..].iter().collect();
            return Some((k, v));
        }
    }
    None
}

/// Items separated by a comma and a space. A comma inside quotes stays.
pub fn split_items(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '"' {
            quoted = !quoted;
        }
        if !quoted && c == ',' && chars.get(i + 1) == Some(&' ') {
            out.push(std::mem::take(&mut cur));
            i += 2;
            continue;
        }
        cur.push(c);
        i += 1;
    }
    out.push(cur);
    out
}

/// A value of a check. None when it can not be read.
pub fn parse_value(text: &str) -> Option<Value> {
    if text == "true" || text == "false" {
        return Some(Value::Bool(text == "true"));
    }
    if text.starts_with('"') {
        let inner = text.get(1..text.len().saturating_sub(1)).unwrap_or("");
        return Some(Value::Text(inner.trim_matches(|c| matches!(c, ' ' | '\t' | '\r' | '\n')).to_string()));
    }
    if let Some(rest) = text.strip_prefix("the quantity ") {
        return match parse_value(rest) {
            Some(Value::Quantity(d, u, false)) => Some(Value::Quantity(d, u, true)),
            _ => None,
        };
    }
    if let Some(rest) = text.strip_prefix("the map ") {
        let mut pairs = Vec::new();
        for p in split_items(rest) {
            let (k, v) = split_pair(&p)?;
            pairs.push((parse_value(&k)?, parse_value(&v)?));
        }
        return Some(Value::Map(pairs));
    }
    if let Some((num, name)) = text.split_once(' ') {
        if crate::units::unit(name).is_some() {
            return Dec::parse(num).map(|d| Value::Quantity(d, name.to_string(), false));
        }
    }
    for (lead, is_set) in [("the list ", false), ("the set ", true)] {
        if let Some(rest) = text.strip_prefix(lead) {
            let items: Option<Vec<Value>> = split_items(rest).iter().map(|x| parse_value(x)).collect();
            let items = items?;
            return Some(if is_set { Value::Set(items) } else { Value::List(items) });
        }
    }
    Dec::parse(text).map(Value::Number)
}

/// Equal as the contract compares values. Numbers by value, text exactly, a set in any order.
pub fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.eq_value(y),
        (Value::Text(x), Value::Text(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::List(x), Value::List(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| values_equal(p, q)),
        (Value::Quantity(x, u, _), Value::Quantity(y, v, _)) => {
            crate::units::convert(x, u, v).is_some_and(|c| c.eq_value(y))
        }
        (Value::Map(x), Value::Map(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.iter().any(|(k2, v2)| values_equal(k, k2) && values_equal(v, v2)))
        }
        (Value::Set(x), Value::Set(y)) => {
            if x.len() != y.len() {
                return false;
            }
            let mut left: Vec<&Value> = y.iter().collect();
            for p in x {
                match left.iter().position(|q| values_equal(p, q)) {
                    Some(i) => {
                        left.remove(i);
                    }
                    None => return false,
                }
            }
            true
        }
        _ => false,
    }
}

/// The check, when the text matches exactly 1 form, or why not.
pub fn parse_check(text: &str) -> Result<Check, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut found = Vec::new();
    for f in forms() {
        if let Some(m) = f.re.match_whole(&chars) {
            found.push((f, m.named()));
        }
    }
    match found.len() {
        0 => Err("it matches none of the check forms".into()),
        1 => {
            let (f, groups) = found.pop().expect("1 form");
            if let Some(v) = groups.get("value") {
                if parse_value(v).is_none() {
                    return Err("its value can not be read".into());
                }
            }
            Ok(Check { number: None, text: text.to_string(), form: f.name, primitive: f.primitive, groups })
        }
        _ => Err(format!("it matches more than one check form, {}",
                         found.iter().map(|(f, _)| f.name).collect::<Vec<_>>().join(", "))),
    }
}

/// The checks of the lines under Checks, and each line that is not one, with the reason.
pub fn parse_checks(lines: &[&str]) -> (Vec<Check>, Vec<(String, String)>) {
    let numbered = Regex::new(r"^(?P<n>[0-9]+)\. (?P<text>.*)$").expect("the numbered pattern");
    let mut checks = Vec::new();
    let mut problems = Vec::new();
    for raw in lines {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let chars: Vec<char> = line.chars().collect();
        let Some(m) = numbered.match_whole(&chars) else {
            problems.push((line.to_string(), "it is not a numbered line, like 1. The file world/x.csv is unchanged.".into()));
            continue;
        };
        match parse_check(&m.name("text").unwrap_or_default()) {
            Ok(mut c) => {
                c.number = m.name("n").and_then(|n| n.parse().ok());
                checks.push(c);
            }
            Err(why) => problems.push((line.to_string(), why)),
        }
    }
    (checks, problems)
}

/// 1 call of the part Actions of a seed, like Call archive.set_request with request_id "DQ0003", status "sent".
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub app: String,
    pub tool: String,
    pub args: Vec<(String, String)>,
}

/// An action line, without its number. The values are a text in double quotes or a number. Design issue 3.
pub fn parse_action(text: &str) -> Result<Action, String> {
    let item = format!("(?:{}|{})", TEXT, NUMBER);
    let re = Regex::new(&format!(r"^Call (?P<app>{a})\.(?P<tool>{a})(?: with (?P<args>{f} {i}(?:, {f} {i})*))?\.$", a = APPNAME, f = FIELD, i = item))
        .expect("the action pattern");
    let chars: Vec<char> = text.chars().collect();
    let m = re.match_whole(&chars).ok_or("it is not of the form Call APP.TOOL with ARG VALUE, ARG VALUE.")?;
    let mut args = Vec::new();
    for part in split_items(&m.name("args").unwrap_or_default()) {
        if part.is_empty() {
            continue;
        }
        let (k, v) = part.split_once(' ').ok_or("an argument lacks its value")?;
        let v = match parse_value(v) {
            Some(Value::Text(t)) => t,
            Some(Value::Number(_)) => v.to_string(),
            _ => return Err(format!("the value of {} is not a text or a number", k)),
        };
        args.push((k.to_string(), v));
    }
    Ok(Action { app: m.name("app").unwrap_or_default(), tool: m.name("tool").unwrap_or_default(), args })
}
