//! A seed, read as scripts/aqc/rules_seed.py reads it, and worked out on its snapshot. ops/aqc_patch2.md, part 3,
//! the command seed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::dec::Dec;
use crate::grammar::{parse_checks, Check, Value};
use crate::json::Json;
use crate::re::Regex;
use crate::working::{evaluate, matches, parse_table, split_inputs, Step};

/// The part of a markdown text under heading, through the line before the next heading of the same level or higher.
pub fn section(text: &str, heading: &str) -> Option<String> {
    let level = heading.chars().take_while(|c| *c == '#').count();
    let lines: Vec<&str> = text.split('\n').collect();
    let start = lines.iter().position(|l| l.trim_end() == heading.trim_end())?;
    let mut out = vec![lines[start]];
    for l in &lines[start + 1..] {
        let h = l.chars().take_while(|c| *c == '#').count();
        if h > 0 && h <= level && l.chars().nth(h) == Some(' ') {
            break;
        }
        out.push(l);
    }
    Some(out.join("\n"))
}

/// The rows of a markdown table, without its header and its rule.
pub fn table_rows(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for line in text.split('\n') {
        let line = line.trim();
        if !line.starts_with('|') {
            continue;
        }
        let inner = line.trim_matches('|');
        let cells: Vec<String> = inner.split('|').map(|c| c.trim().trim_matches('`').to_string()).collect();
        if cells.iter().all(|c| c.chars().all(|ch| matches!(ch, '-' | ':' | ' '))) {
            continue;
        }
        rows.push(cells);
    }
    if rows.is_empty() {
        rows
    } else {
        rows.split_off(1)
    }
}

fn body_lines(text: &str) -> Vec<String> {
    text.split('\n').skip(1).map(str::to_string).collect()
}

fn first_group(pattern: &str, text: &str) -> Option<String> {
    let re = Regex::new(pattern).expect("a seed pattern");
    text.split('\n').find_map(|line| {
        let c: Vec<char> = line.chars().collect();
        re.match_whole(&c).and_then(|m| m.group(1))
    })
}

#[derive(Clone, Debug)]
pub struct Trap {
    pub label: String,
    pub lives: String,
    pub kind: String,
    pub step_or_check: String,
    pub wrong_input: String,
    pub wrong_answer: String,
    /// The optional 7th cell, Settled by. The record, the app query, or the world file and rule that settles the
    /// trap. An app trap needs it. Design issue 3.
    pub settles: String,
}

#[derive(Clone, Debug)]
pub struct Seed {
    pub rel: String,
    pub id: String,
    pub snapshot: String,
    pub stamp: u32,
    pub request: Option<String>,
    pub trail: Vec<String>,
    pub traps: Vec<Trap>,
    pub checks: Vec<Check>,
    pub check_problems: Vec<(String, String)>,
    pub steps: Vec<Step>,
    pub right: Vec<String>,
    pub change_rows: Vec<Vec<String>>,
    /// The step each check names in the column Step of the part Settled by, by the number of the check. A check that
    /// names no step is not here. Design issue 93.
    pub check_steps: BTreeMap<u32, String>,
    /// The form note of each field or column the optional part Forms names, like the cost less the budget, so a loss is
    /// negative. GUIDE.txt writes it after the form of the field. Design issue 93.
    pub forms: BTreeMap<String, String>,
    /// The action script of the reference, the lines of the part Actions without their numbers, like Call
    /// archive.set_request with request_id "DQ0003", status "sent". Design issue 3.
    pub actions: Vec<String>,
}

/// The apps a seed uses, each app its checks or its actions name, in name order. Design issue 3.
pub fn seed_apps(seed: &Seed) -> Vec<String> {
    let mut out: BTreeSet<String> = seed.checks.iter().filter_map(|c| c.groups.get("app").cloned()).collect();
    out.extend(seed.actions.iter().filter_map(|a| crate::grammar::parse_action(a).ok().map(|a| a.app)));
    out.into_iter().collect()
}

/// The lines of the part Actions, without their numbers.
pub fn action_lines(text: &str) -> Vec<String> {
    let re = Regex::new(r"^[0-9]+\. (?P<a>.*)$").expect("the action line pattern");
    body_lines(&section(text, "## Actions").unwrap_or_default()).iter().filter_map(|l| {
        let c: Vec<char> = l.trim().chars().collect();
        re.match_whole(&c).and_then(|m| m.name("a"))
    }).collect()
}

/// The rows of the optional part Forms, a table | Field | Form |, as {field or column: form note}.
pub fn forms_table(text: &str) -> BTreeMap<String, String> {
    table_rows(&section(text, "## Forms").unwrap_or_default())
        .into_iter()
        .filter_map(|r| {
            let name = r.first()?.trim().to_string();
            let note = r.get(1)?.trim().to_string();
            (!name.is_empty() && !note.is_empty()).then_some((name, note))
        })
        .collect()
}

/// The field of a Field check or the column of a table check, the name a form note goes with.
pub fn asked_name(c: &Check) -> Option<&String> {
    match c.primitive {
        "csv_field" => c.groups.get("field"),
        "csv_table" => c.groups.get("column"),
        _ => None,
    }
}

/// The step each check names in the third column, Step, of the part Settled by. A table of 2 columns names none.
pub fn settled_steps(text: &str) -> BTreeMap<u32, String> {
    table_rows(&section(text, "## Settled by").unwrap_or_default())
        .into_iter()
        .filter_map(|r| {
            let n: u32 = r.first()?.trim().parse().ok()?;
            let step = r.get(2)?.trim().to_string();
            (!step.is_empty()).then_some((n, step))
        })
        .collect()
}

impl Seed {
    pub fn parse(rel: &str, text: &str) -> Result<Seed, String> {
        let id = Path::new(rel).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let snapshot = first_group(r"^Snapshot\. (S[0-9]{2})\s*$", text).ok_or("the seed does not name a snapshot")?;
        let stamp = first_group(r"^Schema\. ([0-9]+)\s*$", text).and_then(|s| s.parse().ok()).unwrap_or(0);
        let part = |h: &str| section(text, h).unwrap_or_default();
        let trail = table_rows(&part("## Evidence trail")).into_iter().filter_map(|r| r.first().filter(|c| !c.is_empty()).cloned()).collect();
        let traps = table_rows(&part("## Traps"))
            .into_iter()
            .map(|r| {
                let cell = |i: usize| r.get(i).cloned().unwrap_or_default();
                Trap { label: cell(0), lives: cell(1), kind: cell(2), step_or_check: cell(3), wrong_input: cell(4), wrong_answer: cell(5), settles: cell(6) }
            })
            .collect();
        let check_lines: Vec<String> = body_lines(&part("## Checks")).into_iter().filter(|l| !l.trim().is_empty()).collect();
        let refs: Vec<&str> = check_lines.iter().map(String::as_str).collect();
        let (checks, check_problems) = parse_checks(&refs);
        let steps = parse_table(&table_rows(&part("## Working")))?;
        let right = body_lines(&part("## Right result"))
            .into_iter()
            .filter_map(|l| l.trim().strip_prefix("* ").map(|x| x.trim().to_string()))
            .collect();
        let request = first_group(r"^Arrives as\. (world/\S+?)\.?\s*$", &part("## The request"));
        let change_rows = table_rows(&part("## What can change"));
        let check_steps = settled_steps(text);
        let forms = forms_table(text);
        let actions = action_lines(text);
        Ok(Seed { rel: rel.to_string(), id, snapshot, stamp, request, trail, traps, checks, check_problems, steps, right,
                  change_rows, check_steps, forms, actions })
    }
}

/// A file of a snapshot, by its path from the snapshot folder, like world/sales/orders.csv.
pub fn snapshot_reader(folder: &Path) -> impl Fn(&str) -> Option<String> + '_ {
    move |rel: &str| {
        if rel.split('/').any(|p| p == ".." || p.is_empty()) {
            return None;
        }
        if rel.starts_with("app/") {
            return crate::apps::table_csv(folder, rel);
        }
        let p = folder.join(rel);
        if p.is_symlink() {
            return None;
        }
        std::fs::read_to_string(p).ok().map(|t| t.replace("\r\n", "\n"))
    }
}

/// The steps each step reads, by name, direct and through earlier steps.
fn depends(steps: &[Step]) -> BTreeMap<String, BTreeSet<String>> {
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for s in steps {
        let mut set = BTreeSet::from([s.name.clone()]);
        for input in split_inputs(&s.inputs) {
            if let Some(d) = out.get(&input) {
                set.extend(d.iter().cloned());
            }
        }
        out.insert(s.name.clone(), set);
    }
    out
}

/// The numbers a check states.
pub fn check_numbers(c: &Check) -> Vec<String> {
    let Some(v) = c.groups.get("value") else { return Vec::new() };
    match crate::grammar::parse_value(v) {
        Some(Value::Number(_)) => vec![v.clone()],
        Some(Value::Quantity(..)) => vec![v.trim_start_matches("the quantity ").split(' ').next().unwrap_or("").to_string()],
        Some(Value::List(items)) | Some(Value::Set(items)) => {
            let raw = v.splitn(3, ' ').nth(2).unwrap_or("");
            crate::grammar::split_items(raw).into_iter().zip(items).filter(|(_, i)| matches!(i, Value::Number(_))).map(|(t, _)| t).collect()
        }
        _ => Vec::new(),
    }
}

/// Why a unit trap can not be proven, or None. The check wants a quantity, and the wrong answer is a number or a
/// quantity of the same kind that the grader does not read as the right value. Design issue 2.
pub fn unit_trap_problem(right: Option<&Value>, wrong: &str) -> Option<String> {
    let Some(Value::Quantity(_, unit, _)) = right else {
        return Some("check CHECK does not want a quantity, a number with a unit".into());
    };
    match crate::grammar::parse_value(wrong) {
        Some(Value::Number(_)) => {}
        Some(Value::Quantity(_, u, _)) if crate::units::convert(&Dec::zero(), &u, unit).is_some() => {}
        Some(Value::Quantity(..)) => return Some(format!("its wrong value has a unit of another kind than {}", unit)),
        _ => return Some("its wrong value can not be read as a number or a quantity".into()),
    }
    if crate::grade::cell_equals(wrong, right.expect("a value")) {
        return Some("its wrong value is the value check CHECK wants, in an equivalent unit".into());
    }
    None
}

/// Why a set trap can not be proven, or None. The check wants a set or a map, and the decoy is 1 item, or 1 pair of a
/// map written KEY to VALUE, that the right value lacks. Design issue 2.
pub fn set_trap_problem(right: Option<&Value>, decoy: &str) -> Option<String> {
    match right {
        Some(Value::Set(items)) => match crate::grammar::parse_value(decoy) {
            Some(d @ (Value::Text(_) | Value::Number(_))) => {
                if items.iter().any(|i| crate::grammar::values_equal(i, &d)) {
                    Some("its decoy is an item of the set check CHECK wants".into())
                } else {
                    None
                }
            }
            _ => Some("its decoy is not 1 item, a text in double quotes or a number".into()),
        },
        Some(Value::Map(pairs)) => match crate::grammar::parse_value(&format!("the map {}", decoy)) {
            Some(Value::Map(d)) if d.len() == 1 => {
                if pairs.iter().any(|(k, _)| crate::grammar::values_equal(k, &d[0].0)) {
                    Some("its decoy names a key of the map check CHECK wants".into())
                } else {
                    None
                }
            }
            _ => Some("its decoy is not 1 pair, written KEY to VALUE".into()),
        },
        _ => Some("check CHECK does not want a set or a map".into()),
    }
}

/// The value texts of the replies a set trap proves wrong. The first adds the decoy. Each other drops 1 right item.
/// Design issue 2.
pub fn set_trap_values(value: &str, decoy: &str) -> Vec<String> {
    let (lead, rest) = if let Some(r) = value.strip_prefix("the map ") { ("the map ", r) } else { ("the set ", value.strip_prefix("the set ").unwrap_or(value)) };
    let items = crate::grammar::split_items(rest);
    let mut out = vec![format!("{}{}, {}", lead, rest, decoy)];
    for k in 0..items.len() {
        let left: Vec<String> = items.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, x)| x.clone()).collect();
        out.push(if left.is_empty() { "\"\"".to_string() } else { format!("{}{}", lead, left.join(", ")) });
    }
    out
}

/// The value texts of the replies a unit trap proves right, the right value in each other unit of its kind, each with
/// its unit. Design issue 2.
pub fn unit_trap_values(value: &str) -> Vec<(String, String)> {
    let Some(Value::Quantity(n, unit, open)) = crate::grammar::parse_value(value) else { return Vec::new() };
    let lead = if open { "the quantity " } else { "" };
    let places = if n.exp < 0 { -n.exp } else { 0 };
    crate::units::equivalents(&unit).iter().skip(1).filter_map(|u| {
        let v = crate::units::convert(&n, &unit, u.name)?.round_half_up(places + 12);
        let text = v.to_plain();
        let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text };
        Some((u.name.to_string(), format!("{}{} {}", lead, text, u.name)))
    }).collect()
}

/// True for a trap that owns a check of an app, or that names a path of app data, app/APP/TABLE.csv, in Where it
/// lives or in its wrong input. Design issue 3.
pub fn is_app_trap(seed: &Seed, t: &Trap, owns: &[u32]) -> bool {
    owns.iter().any(|n| seed.checks.iter().any(|c| c.number == Some(*n) && c.primitive.starts_with("app_")))
        || t.lives.contains("app/") || t.wrong_input.contains("app/") || t.wrong_input.starts_with("Call ")
}

#[derive(Clone, Debug)]
pub struct TrapResult {
    pub index: usize,
    pub kind: String,
    /// For a number trap, the answer the Working table gives with the wrong input.
    pub worked_wrong: Option<Dec>,
    /// For a number trap, each step's value with the wrong input.
    pub wrong_values: BTreeMap<String, Dec>,
    /// The numbers of the checks this trap owns.
    pub owns: Vec<u32>,
    /// What is wrong with the trap, when it can not be worked out.
    pub problem: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Worked {
    pub values: BTreeMap<String, Dec>,
    pub answer_step: String,
    pub traps: Vec<TrapResult>,
}

/// Work out the table of the seed on its snapshot, and each trap.
pub fn work(seed: &Seed, files: &dyn Fn(&str) -> Option<String>) -> Result<Worked, String> {
    if !seed.check_problems.is_empty() {
        let (line, why) = &seed.check_problems[0];
        return Err(format!("the check {} can not be read, since {}", line, why));
    }
    let last = seed.steps.last().ok_or("the seed lacks a Working table")?;
    let values = evaluate(&seed.steps, files, &BTreeMap::new())?;
    for s in &seed.steps {
        if !matches(&values[&s.name], &s.value) {
            return Err(format!("step {} works out to {}, not {}", s.name, values[&s.name].to_sci(), s.value));
        }
    }
    let deps = depends(&seed.steps);
    // A check that names its step gives the value of that step. Design issue 93.
    for (n, step) in &seed.check_steps {
        let Some(c) = seed.checks.iter().find(|c| c.number == Some(*n)) else {
            return Err(format!("the part Settled by names check {}, which is not a check of the seed", n));
        };
        let Some(v) = values.get(step) else {
            return Err(format!("check {} names the step {}, which is not a step of the Working table", n, step));
        };
        if !check_numbers(c).iter().any(|x| matches(v, x)) {
            return Err(format!("check {} names the step {}, which does not hold a number of the check", n, step));
        }
    }
    // A trap owns each check whose number a step that reads the trap step gives. A check that names its step is owned
    // only when that step reads the trap step, so 2 checks of the same value do not alias. Design issue 93.
    let owners = |trap_step: &str| -> Vec<u32> {
        seed.checks
            .iter()
            .filter(|c| match c.number.and_then(|n| seed.check_steps.get(&n)) {
                Some(named) => deps[named].contains(trap_step),
                None => check_numbers(c).iter().any(|n| {
                    seed.steps.iter().any(|s| matches(&values[&s.name], n) && deps[&s.name].contains(trap_step))
                }),
            })
            .filter_map(|c| c.number)
            .collect()
    };
    let mut traps = Vec::new();
    for (i, t) in seed.traps.iter().enumerate() {
        let mut r = TrapResult { index: i + 1, kind: t.kind.clone(), worked_wrong: None, wrong_values: BTreeMap::new(), owns: Vec::new(), problem: None };
        match t.kind.as_str() {
            "number" => {
                if !deps.contains_key(&t.step_or_check) {
                    r.problem = Some(format!("its step {} is not a step of the Working table", t.step_or_check));
                } else {
                    let over = BTreeMap::from([(t.step_or_check.clone(), t.wrong_input.clone())]);
                    match evaluate(&seed.steps, files, &over) {
                        Ok(wrong) => {
                            let got = wrong[&last.name].clone();
                            if matches(&got, &last.value) {
                                r.problem = Some("it does not change the answer".into());
                            } else if !matches(&got, &t.wrong_answer) {
                                r.problem = Some(format!("it changes the answer to {}, not to {}", got.to_sci(), t.wrong_answer));
                            }
                            r.worked_wrong = Some(got);
                            r.wrong_values = wrong;
                        }
                        Err(e) => r.problem = Some(format!("it can not be worked out, since {}", e)),
                    }
                    r.owns = owners(&t.step_or_check);
                }
            }
            "guard" => {
                let n: Option<u32> = t.step_or_check.parse().ok();
                match n.and_then(|n| seed.checks.iter().find(|c| c.number == Some(n))) {
                    Some(c) if c.forbids() => r.owns = vec![n.expect("a number")],
                    Some(_) => r.problem = Some(format!("check {} does not forbid anything", t.step_or_check)),
                    None => r.problem = Some(format!("check {} is not a check of the seed", t.step_or_check)),
                }
            }
            "value" => {
                // A value trap names a field of a worksheet, or a cell of a table, and the wrong value a careless
                // solver would write there, like a wrong ID or false for true. Design issues 31 and 92.
                let n: Option<u32> = t.step_or_check.parse().ok();
                match n.and_then(|n| seed.checks.iter().find(|c| c.number == Some(n))) {
                    Some(c) if c.primitive == "csv_field" || c.primitive == "csv_table" || c.primitive == "app_record" || c.primitive == "app_new_record" => {
                        let right = c.groups.get("value").and_then(|v| crate::grammar::parse_value(v));
                        match (crate::grammar::parse_value(&t.wrong_answer), right) {
                            // The grader compares by value, so a wrong value that the grader reads as the right
                            // one is no trap. Design issue 58.
                            (Some(w), Some(v)) if !crate::grammar::values_equal(&w, &v) && !crate::grade::cell_equals(&t.wrong_answer, &v) => r.owns = vec![n.expect("a number")],
                            (Some(_), Some(_)) => r.problem = Some(format!("its wrong value is the value check {} wants", t.step_or_check)),
                            _ => r.problem = Some("its wrong value can not be read as a value of a check".into()),
                        }
                    }
                    Some(_) => r.problem = Some(format!("check {} is not a field of a worksheet, a cell of a table, or a record of an app", t.step_or_check)),
                    None => r.problem = Some(format!("check {} is not a check of the seed", t.step_or_check)),
                }
            }
            // A unit trap names a field or a cell whose value is a quantity, and the value a careless solver writes
            // in the wrong unit. A set trap names a field or a cell whose value is a set or a map, and the decoy item
            // a careless solver puts in. Design issue 2.
            "unit" | "set" => {
                let n: Option<u32> = t.step_or_check.parse().ok();
                match n.and_then(|n| seed.checks.iter().find(|c| c.number == Some(n))) {
                    Some(c) if c.primitive == "csv_field" || c.primitive == "csv_table" || c.primitive == "app_record" || c.primitive == "app_new_record" => {
                        let right = c.value();
                        r.problem = if t.kind == "unit" { unit_trap_problem(right.as_ref(), &t.wrong_answer) } else { set_trap_problem(right.as_ref(), &t.wrong_answer) }
                            .map(|why| why.replace("CHECK", &t.step_or_check));
                        if r.problem.is_none() {
                            r.owns = vec![n.expect("a number")];
                        }
                    }
                    Some(_) => r.problem = Some(format!("check {} is not a field of a worksheet, a cell of a table, or a record of an app", t.step_or_check)),
                    None => r.problem = Some(format!("check {} is not a check of the seed", t.step_or_check)),
                }
            }
            k => r.problem = Some(format!("its kind {} is not number, guard, value, unit, or set", k)),
        }
        // An app trap owns a check of an app, or lives in app data. verifier.json records it as a file trap, so its
        // wrong input names the app record, the query, or the action that leads to the wrong answer, and its 7th
        // cell names the record that settles it. Design issue 3.
        if r.problem.is_none() && is_app_trap(seed, t, &r.owns) {
            if t.wrong_input.trim().is_empty() {
                r.problem = Some("it is an app trap, so its Wrong input names the app record, the query, or the action that leads to the wrong answer".into());
            } else if t.settles.trim().is_empty() {
                r.problem = Some("it is an app trap, so its 7th cell, Settled by, names the app record, the query, or the world file and rule that settles it".into());
            }
        }
        traps.push(r);
    }
    Ok(Worked { values, answer_step: last.name.clone(), traps })
}

/// The snapshot folder of a snapshot ID, under snapshots.
pub fn snapshot_folder(root: &Path, sid: &str) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root.join("snapshots")).ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir() && !p.is_symlink() && p.file_name().map_or(false, |n| n.to_string_lossy().starts_with(&format!("{}_", sid))))
        .collect();
    found.sort();
    found.into_iter().next()
}

fn s(v: &str) -> Json {
    Json::Str(v.to_string())
}

/// The canonical seed.json of a worked seed.
pub fn seed_json(seed: &Seed, w: &Worked) -> Json {
    let checks = seed.checks.iter().map(|c| {
        let mut m = vec![
            ("id".into(), Json::Num(c.number.unwrap_or(0).to_string())),
            ("form".into(), s(c.form)),
            ("primitive".into(), s(c.primitive)),
            ("text".into(), s(&c.text)),
            ("groups".into(), Json::Obj(c.groups.iter().map(|(k, v)| (k.clone(), s(v))).collect())),
        ];
        // Only a check that names its step carries the key, so a seed without the column Step gives the same bytes.
        if let Some(step) = c.number.and_then(|n| seed.check_steps.get(&n)) {
            m.push(("step".into(), s(step)));
        }
        // Only a check whose field or column has a row in the part Forms carries its note, so a seed without the part
        // gives the same bytes. Design issue 93.
        if let Some(note) = asked_name(c).and_then(|n| seed.forms.get(n)) {
            m.push(("form_note".into(), s(note)));
        }
        Json::Obj(m)
    }).collect();
    let steps = seed.steps.iter().map(|st| {
        Json::Obj(vec![
            ("name".into(), s(&st.name)),
            ("op".into(), s(&st.op)),
            ("inputs".into(), s(&st.inputs)),
            ("value".into(), s(&st.value)),
            ("worked".into(), s(&w.values[&st.name].to_sci())),
        ])
    }).collect();
    let traps = seed.traps.iter().zip(&w.traps).map(|(t, r)| {
        let mut m = vec![
            ("n".into(), Json::Num(r.index.to_string())),
            ("fact".into(), s(&t.label)),
            ("lives".into(), s(&t.lives)),
            ("kind".into(), s(&t.kind)),
            ("step_or_check".into(), s(&t.step_or_check)),
            ("owns".into(), Json::Arr(r.owns.iter().map(|n| Json::Num(n.to_string())).collect())),
        ];
        if t.kind == "number" {
            m.push(("wrong_input".into(), s(&t.wrong_input)));
            m.push(("wrong_answer".into(), s(&t.wrong_answer)));
            m.push(("worked_wrong".into(), r.worked_wrong.as_ref().map_or(Json::Null, |d| s(&d.to_sci()))));
        } else {
            // A value trap always carries its wrong answer. Any other cell the seed writes goes through too, so
            // verifier.json records the trap as the seed writes it. An empty cell stays out, as before. Design
            // issue 93.
            if !t.wrong_input.is_empty() {
                m.push(("wrong_input".into(), s(&t.wrong_input)));
            }
            if t.kind == "value" || !t.wrong_answer.is_empty() {
                m.push(("wrong_answer".into(), s(&t.wrong_answer)));
            }
        }
        if !t.settles.is_empty() {
            m.push(("settled_by".into(), s(&t.settles)));
        }
        m.push(("problem".into(), r.problem.as_deref().map_or(Json::Null, s)));
        Json::Obj(m)
    }).collect();
    let mut out = vec![
        ("id".into(), s(&seed.id)),
        ("path".into(), s(&seed.rel)),
        ("snapshot".into(), s(&seed.snapshot)),
        ("stamp".into(), Json::Num(seed.stamp.to_string())),
        ("request".into(), seed.request.as_deref().map_or(Json::Null, s)),
        ("trail".into(), Json::Arr(seed.trail.iter().map(|x| s(x)).collect())),
        ("checks".into(), Json::Arr(checks)),
        ("steps".into(), Json::Arr(steps)),
        ("answer".into(), Json::Obj(vec![
            ("step".into(), s(&w.answer_step)),
            ("value".into(), s(&w.values[&w.answer_step].to_sci())),
        ])),
        ("traps".into(), Json::Arr(traps)),
        ("right".into(), Json::Arr(seed.right.iter().map(|x| s(x)).collect())),
        ("change".into(), Json::Arr(seed.change_rows.iter().map(|r| Json::Arr(r.iter().map(|c| s(c)).collect())).collect())),
        ("contract_version".into(), Json::Num(crate::CONTRACT_VERSION.to_string())),
    ];
    // A seed without apps keeps the seed.json it had before apps. Design issue 3.
    if !seed.actions.is_empty() {
        out.push(("actions".into(), Json::Arr(seed.actions.iter().map(|a| s(a)).collect())));
    }
    Json::Obj(out)
}

fn text_at(j: &Json, key: &str) -> String {
    j.get(key).and_then(Json::as_str).unwrap_or("").to_string()
}

impl Seed {
    /// The seed that seed.json holds, read back so build and vary need only that file.
    pub fn from_json(j: &Json) -> Result<Seed, String> {
        let lines: Vec<String> = j.get("checks").ok_or("seed.json lacks the checks")?.as_arr().iter()
            .map(|c| format!("{}. {}", c.get("id").map_or(String::new(), |n| if let Json::Num(x) = n { x.clone() } else { String::new() }), text_at(c, "text")))
            .collect();
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let (checks, check_problems) = parse_checks(&refs);
        let check_steps = j.get("checks").map(|a| a.as_arr().iter().filter_map(|c| {
            let n = match c.get("id") { Some(Json::Num(x)) => x.parse().ok()?, _ => return None };
            c.get("step").and_then(Json::as_str).map(|st| (n, st.to_string()))
        }).collect()).unwrap_or_default();
        let mut forms = BTreeMap::new();
        if let Some(a) = j.get("checks") {
            for (c, raw) in checks.iter().zip(a.as_arr().iter()) {
                if let (Some(name), Some(note)) = (asked_name(c), raw.get("form_note").and_then(Json::as_str)) {
                    forms.entry(name.clone()).or_insert_with(|| note.to_string());
                }
            }
        }
        let steps = j.get("steps").ok_or("seed.json lacks the steps")?.as_arr().iter()
            .map(|st| Step { name: text_at(st, "name"), op: text_at(st, "op"), inputs: text_at(st, "inputs"), value: text_at(st, "value") })
            .collect();
        let traps = j.get("traps").map(|t| t.as_arr().iter().map(|t| Trap {
            label: text_at(t, "fact"), lives: text_at(t, "lives"), kind: text_at(t, "kind"),
            step_or_check: text_at(t, "step_or_check"), wrong_input: text_at(t, "wrong_input"), wrong_answer: text_at(t, "wrong_answer"),
            settles: text_at(t, "settled_by"),
        }).collect()).unwrap_or_default();
        let strs = |key: &str| -> Vec<String> { j.get(key).map(|a| a.as_arr().iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default() };
        Ok(Seed {
            rel: text_at(j, "path"),
            id: text_at(j, "id"),
            snapshot: text_at(j, "snapshot"),
            stamp: j.get("stamp").and_then(|n| if let Json::Num(x) = n { x.parse().ok() } else { None }).unwrap_or(0),
            request: j.get("request").and_then(Json::as_str).map(str::to_string),
            trail: strs("trail"),
            traps,
            checks,
            check_problems,
            steps,
            right: strs("right"),
            change_rows: j.get("change").map(|a| a.as_arr().iter().map(|r| r.as_arr().iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).collect()).unwrap_or_default(),
            check_steps,
            forms,
            actions: strs("actions"),
        })
    }
}
