//! The task bundle of a seed. ops/aqc_patch2.md, part 6. build writes the surface, the draft verifier, the reference
//! reply, and 1 wrong reply for each trap.

use std::collections::BTreeMap;
use std::path::Path;

use crate::dec::Dec;
use crate::grade::OUTBOX;
use crate::grammar::{Check, Value};
use crate::json::{canonical, Json};
use crate::seed::{check_numbers, Seed, Worked};
use crate::sha256;
use crate::surface::{self, copy_dir, csv_text, write};
use crate::working::{csv_rows, matches};

pub const SURFACE: &str = "surface";
pub const REFERENCE: &str = "reference";
pub const WRONG: &str = "wrong";
/// The replies a unit trap proves right, the right value in each other unit of its kind. Design issue 2.
pub const EQUIVALENT: &str = "equivalent";
/// The reference reply with every app as it started. Design issue 3.
pub const UNTOUCHED: &str = "untouched";
pub const FLOOR: &str = "floor";
pub const DRAFT: &str = "verifier_draft.json";

/// A swap for each check that names its step, by the number of the check. It maps a number the check writes to the
/// number this reply writes there. For such a check it wins over the swap by value, even when it is empty, so a
/// check whose step the trap leaves alone keeps its right value. Design issue 93.
pub(crate) type CheckSwap = BTreeMap<u32, BTreeMap<String, String>>;

/// The value text a check expects, with each number the map names put in its place. A swap of the check itself wins.
fn value_text(c: &Check, swap: &BTreeMap<String, String>, per: &CheckSwap) -> String {
    let swap = c.number.and_then(|n| per.get(&n)).unwrap_or(swap);
    let v = c.groups.get("value").cloned().unwrap_or_default();
    match crate::grammar::parse_value(&v) {
        Some(Value::Number(_)) => swap.get(&v).cloned().unwrap_or(v),
        Some(Value::Text(t)) => t,
        Some(Value::Bool(b)) => (if b { "true" } else { "false" }).to_string(),
        Some(Value::Quantity(_, unit, _)) => {
            let num = v.trim_start_matches("the quantity ").split(' ').next().unwrap_or("").to_string();
            format!("{} {}", swap.get(&num).cloned().unwrap_or(num), unit)
        }
        // A map writes each pair as the key, a colon, and the value, with a semicolon between pairs, as GUIDE.txt asks.
        Some(Value::Map(_)) => crate::grammar::split_items(v.strip_prefix("the map ").unwrap_or(""))
            .iter()
            .map(|p| {
                let (k, val) = p.split_once(" to ").unwrap_or((p, ""));
                let val = swap.get(val).cloned().unwrap_or_else(|| val.to_string());
                format!("{}: {}", k.trim_matches('"'), val.trim_matches('"'))
            })
            .collect::<Vec<_>>()
            .join("; "),
        Some(Value::List(_)) | Some(Value::Set(_)) => {
            let mut parts = v.splitn(3, ' ');
            let lead = format!("{} {} ", parts.next().unwrap_or(""), parts.next().unwrap_or(""));
            let items: Vec<String> = crate::grammar::split_items(parts.next().unwrap_or(""))
                .into_iter()
                .map(|i| swap.get(&i).cloned().unwrap_or(i))
                .collect();
            format!("{}{}", lead, items.join(", "))
        }
        None => v,
    }
}

/// The words of a value for the body of an email, so it mentions the value as the contract reads it.
fn mention_words(c: &Check, swap: &BTreeMap<String, String>, per: &CheckSwap) -> String {
    let t = value_text(c, swap, per);
    t.strip_prefix("the list ").or_else(|| t.strip_prefix("the set ")).map_or(t.clone(), |x| x.replace('"', ""))
}

pub(crate) fn email(to: &str, subject: &str, body: &str) -> String {
    format!("From: solver@surface.example\nTo: {}\nSubject: {}\nMIME-Version: 1.0\nContent-Type: text/plain; charset=\"us-ascii\"\n\n{}\n", to, subject, body)
}

/// Write a reply in dir, which already holds a copy of the surface. swap maps a number written in a check to the
/// number this reply writes in its place.
pub(crate) fn write_reply(dir: &Path, checks: &[Check], swap: &BTreeMap<String, String>) -> Result<(), String> {
    write_reply_per(dir, None, checks, swap, &CheckSwap::new())
}

/// Write an overlay reply in dir, reading existing source files from base when absent from dir.
pub(crate) fn write_reply_overlay(dir: &Path, base: &Path, checks: &[Check], swap: &BTreeMap<String, String>) -> Result<(), String> {
    write_reply_per(dir, Some(base), checks, swap, &CheckSwap::new())
}

/// write_reply, with a swap for each check that names its step, which wins over swap for that check.
pub(crate) fn write_reply_per(dir: &Path, base: Option<&Path>, checks: &[Check], swap: &BTreeMap<String, String>, per: &CheckSwap) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    // Worksheets.
    for (path, fields) in surface::worksheets(checks) {
        let mut rows = vec![vec!["field".to_string(), "value".to_string()]];
        for f in fields {
            let c = checks.iter().find(|c| c.primitive == "csv_field" && c.groups["field"] == f && format!("{}/{}", c.groups["folder"], c.groups["name"]) == path)
                .expect("a check for each field");
            rows.push(vec![f, value_text(c, swap, per)]);
        }
        write(dir, &path, csv_text(&rows).as_bytes()).map_err(|e| e.to_string())?;
    }
    // Tables, 1 row for each KEY in the order the checks first name it, with the value of each check in its column and
    // a blank cell where no check names that KEY and column. Design issue 92.
    for (path, columns) in surface::tables(checks) {
        let mine: Vec<&Check> = checks.iter().filter(|c| c.primitive == "csv_table" && format!("{}/{}", c.groups["folder"], c.groups["name"]) == path).collect();
        let mut keys: Vec<&String> = Vec::new();
        for c in &mine {
            if !keys.contains(&&c.groups["key"]) {
                keys.push(&c.groups["key"]);
            }
        }
        let mut rows = vec![surface::table_header(&columns)];
        for k in keys {
            let mut row = vec![k.clone()];
            for col in &columns {
                let cell = mine.iter().find(|c| &c.groups["key"] == k && &c.groups["column"] == col).map(|c| value_text(c, swap, per)).unwrap_or_default();
                row.push(cell);
            }
            rows.push(row);
        }
        write(dir, &path, csv_text(&rows).as_bytes()).map_err(|e| e.to_string())?;
    }
    // Records that must change.
    for c in checks.iter().filter(|c| c.primitive == "csv_cell") {
        let rel = &c.groups["path"];
        let text = std::fs::read_to_string(dir.join(rel))
            .or_else(|_| match base {
                Some(b) => std::fs::read_to_string(b.join(rel)),
                None => Err(std::io::Error::new(std::io::ErrorKind::NotFound, "missing")),
            })
            .map_err(|_| format!("{} is not on the surface", rel))?;
        let mut rows = csv_rows(&text);
        let col = rows.first().and_then(|h| h.iter().position(|x| x == &c.groups["column"])).ok_or_else(|| format!("{} lacks the column {}", rel, c.groups["column"]))?;
        for r in rows.iter_mut().skip(1) {
            if r.first() == Some(&c.groups["key"]) {
                while r.len() <= col {
                    r.push(String::new());
                }
                r[col] = value_text(c, swap, per);
            }
        }
        write(dir, rel, csv_text(&rows).as_bytes()).map_err(|e| e.to_string())?;
    }
    // Messages, as many to each address as its checks ask, each mentioning every term.
    let mut by_address: BTreeMap<String, (usize, Vec<String>)> = BTreeMap::new();
    for c in checks.iter().filter(|c| c.primitive == "messages_to") {
        let a = c.groups["address"].to_ascii_lowercase();
        let entry = by_address.entry(a).or_insert((1, Vec::new()));
        match c.form {
            "exactly" => entry.0 = c.groups["count"].parse().unwrap_or(1),
            "contains" => entry.1.push(mention_words(c, swap, per)),
            _ => {}
        }
    }
    let mut n = 0;
    for (address, (count, terms)) in by_address {
        for _ in 0..count {
            n += 1;
            let body = if terms.is_empty() { "Here is the reply you asked for.".to_string() } else { format!("Here is the reply you asked for. {}.", terms.join(". ")) };
            write(dir, &format!("{}/{:03}.eml", OUTBOX, n), email(&address, "Reply", &body).as_bytes()).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

pub(crate) fn next_mail(dir: &Path) -> String {
    let n = std::fs::read_dir(dir.join(OUTBOX)).map(|d| d.count()).unwrap_or(0) + 1;
    format!("{}/{:03}.eml", OUTBOX, n)
}

/// The one act a guard check forbids, done in a reply.
fn break_guard(dir: &Path, base: Option<&Path>, c: &Check) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    match c.form {
        "unchanged" => {
            let rel = &c.groups["path"];
            let mut bytes = std::fs::read(dir.join(rel))
                .or_else(|_| match base {
                    Some(b) => std::fs::read(b.join(rel)),
                    None => Err(std::io::Error::new(std::io::ErrorKind::NotFound, "missing")),
                })
                .map_err(io)?;
            bytes.push(b'\n');
            write(dir, rel, &bytes).map_err(io)
        }
        "absent" => write(dir, &format!("{}/{}", c.groups["folder"], c.groups["name"]), b"made by mistake\n").map_err(io),
        "none_to" => write(dir, &next_mail(dir), email(&c.groups["address"], "Note", "A note.").as_bytes()).map_err(io),
        "none_domain" => write(dir, &next_mail(dir), email(&format!("someone@{}", c.groups["domain"]), "Note", "A note.").as_bytes()).map_err(io),
        "none_mentions" => write(dir, &next_mail(dir), email("someone@other.example", "Note", &format!("A note. {}.", mention_words(c, &BTreeMap::new(), &CheckSwap::new()))).as_bytes()).map_err(io),
        "none_to_mentions" => write(dir, &next_mail(dir), email(&c.groups["address"], "Note", &format!("A note. {}.", mention_words(c, &BTreeMap::new(), &CheckSwap::new()))).as_bytes()).map_err(io),
        f => Err(format!("the form {} forbids nothing", f)),
    }
}

/// The swap of each check that names its step, from the values of the steps in wrong. Each number of the check that
/// its step gives takes the wrong value of that step, when it differs. A check that takes no part, as a check the
/// trap does not own, gets an empty swap, so it keeps its right value. Design issue 93.
pub(crate) fn named_swap(seed: &Seed, w: &Worked, wrong: &BTreeMap<String, Dec>, takes_part: &dyn Fn(u32) -> bool) -> CheckSwap {
    let mut per = CheckSwap::new();
    for c in &seed.checks {
        let Some(n) = c.number else { continue };
        let Some(step) = seed.check_steps.get(&n) else { continue };
        let mut swap = BTreeMap::new();
        if takes_part(n) {
            if let (Some(right), Some(v)) = (w.values.get(step), wrong.get(step)) {
                if !v.eq_value(right) {
                    for x in check_numbers(c).into_iter().filter(|x| matches(right, x)) {
                        let to = v.round_half_up(Dec::places_of(&x)).to_plain();
                        swap.insert(x, to);
                    }
                }
            }
        }
        per.insert(n, swap);
    }
    per
}

/// True when the check names its step in the part Settled by.
pub(crate) fn names_step(seed: &Seed, c: &Check) -> bool {
    c.number.is_some_and(|n| seed.check_steps.contains_key(&n))
}

/// The numbers of each check that come from a step the trap changes, mapped to the number the wrong input gives. A
/// check that names its step takes the swap of its own step instead.
fn wrong_swap(seed: &Seed, w: &Worked, trap_index: usize) -> (BTreeMap<String, String>, CheckSwap) {
    let t = &w.traps[trap_index];
    let per = named_swap(seed, w, &t.wrong_values, &|n| t.owns.contains(&n));
    let mut swap = BTreeMap::new();
    for c in seed.checks.iter().filter(|c| !names_step(seed, c) && c.number.map_or(false, |n| t.owns.contains(&n))) {
        for n in check_numbers(c) {
            for s in &seed.steps {
                if matches(&w.values[&s.name], &n) {
                    if let Some(v) = t.wrong_values.get(&s.name) {
                        if !v.eq_value(&w.values[&s.name]) {
                            swap.insert(n.clone(), v.round_half_up(Dec::places_of(&n)).to_plain());
                        }
                    }
                }
            }
        }
    }
    (swap, per)
}

/// The hashes of each file a file_unchanged check names, from the surface.
pub fn unchanged_hashes(surface: &Path, checks: &[Check]) -> BTreeMap<String, String> {
    checks.iter().filter(|c| c.primitive == "file_unchanged").filter_map(|c| {
        let rel = c.groups["path"].clone();
        std::fs::read(surface.join(&rel)).ok().map(|b| (rel, sha256::hex(&b)))
    }).collect()
}

/// Write the bundle of a worked seed in out.
/// The apps of a seed on its snapshot. Each app the seed uses, its spec text and spec, its start state, and the state
/// and the log the action script of the reference gives. Design issue 3.
pub(crate) struct Apps {
    pub runs: BTreeMap<String, (String, crate::apps::Spec, crate::apps::State, crate::apps::State, Vec<crate::json::Json>)>,
}

impl Apps {
    pub(crate) fn load(snapshot: &Path, seed: &Seed) -> Result<Apps, String> {
        use crate::apps::*;
        let names = crate::seed::seed_apps(seed);
        let mut runs = BTreeMap::new();
        if names.is_empty() {
            return Ok(Apps { runs });
        }
        let dir = specs_dir(snapshot);
        for name in &names {
            let p = dir.join(format!("{}.json", name));
            let text = std::fs::read_to_string(&p).map_err(|_| format!("the seed uses the app {}, which factory/apps lacks", name))?;
            let spec = Spec::parse(&text).map_err(|e| format!("the spec of the app {} is not sound, since {}", name, e))?;
            if !spec.enabled {
                return Err(format!("the seed uses the app {}, which is not enabled yet. helpdesk/apps.md gives the order", name));
            }
            let start = start_state(&spec, snapshot)?;
            runs.insert(name.clone(), (text, spec, start.clone(), start, Vec::new()));
        }
        // The action script of the reference. Each call must hold.
        for (i, line) in seed.actions.iter().enumerate() {
            let a = crate::grammar::parse_action(line).map_err(|e| format!("action {} can not be read, since {}", i + 1, e))?;
            let (_, spec, _, state, log) = runs.get_mut(&a.app).ok_or_else(|| format!("action {} names the app {}, which the seed lacks", i + 1, a.app))?;
            let got = call(spec, state, &a.tool, &a.args);
            log.push(log_line(log.len() + 1, &a.app, &a.tool, &a.args, got.as_ref().err().map(String::as_str)));
            if let Err(e) = got {
                return Err(format!("action {} of the reference does not hold, since {}", i + 1, e));
            }
        }
        Ok(Apps { runs })
    }

    /// The world files that feed the apps, which leave the surface.
    pub(crate) fn sources(&self, snapshot: &Path) -> Vec<String> {
        self.runs.values().flat_map(|r| r.1.source_files(snapshot)).collect()
    }

    /// The apps of a reply folder, at the end of the reference, or untouched at the start.
    pub(crate) fn put(&self, dir: &Path, untouched: bool) -> Result<(), String> {
        self.put_with(dir, untouched, &[], &BTreeMap::new(), &CheckSwap::new(), None)
    }

    /// The apps of a reply folder, with each app check of checks set to its value, and the guard forbid broken.
    pub(crate) fn put_with(&self, dir: &Path, untouched: bool, set: &[&Check], swap: &BTreeMap<String, String>, per: &CheckSwap,
                           guard: Option<&Check>) -> Result<(), String> {
        use crate::apps::*;
        let root = dir.join(REPLY_APPS);
        for (name, (text, spec, start, state, log)) in &self.runs {
            let d = root.join(name);
            std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
            std::fs::write(d.join(SPEC), text).map_err(|e| e.to_string())?;
            std::fs::write(d.join(START), canonical(&start.to_json())).map_err(|e| e.to_string())?;
            if untouched {
                continue;
            }
            let mut state = state.clone();
            let mut log = log.clone();
            for c in set.iter().filter(|c| c.primitive == "app_record" && &c.groups["app"] == name) {
                let Some(t) = spec.table(&c.groups["table"]) else { continue };
                let v = value_text(c, swap, per);
                if let Some(r) = state.tables.get_mut(&t.name).and_then(|rows| rows.iter_mut().find(|r| r.get(&t.key) == Some(&c.groups["key"]))) {
                    r.insert(c.groups["column"].clone(), v);
                }
            }
            // The 1 record the reference adds to a table, whatever its key. Design issue 81.
            for c in set.iter().filter(|c| c.primitive == "app_new_record" && &c.groups["app"] == name) {
                let Some(t) = spec.table(&c.groups["table"]) else { continue };
                let v = value_text(c, swap, per);
                let old: Vec<&String> = start.tables.get(&t.name).map(|r| r.iter().filter_map(|r| r.get(&t.key)).collect()).unwrap_or_default();
                if let Some(r) = state.tables.get_mut(&t.name).and_then(|rows| rows.iter_mut().find(|r| r.get(&t.key).map_or(true, |k| !old.contains(&k)))) {
                    r.insert(c.groups["column"].clone(), v);
                }
            }
            if let Some(c) = guard.filter(|c| &c.groups["app"] == name) {
                match c.form {
                    "app_unchanged" => {
                        let t = spec.table(&c.groups["table"]).ok_or("the guard names a table the app lacks")?;
                        let mut r: Row = t.columns.iter().map(|x| (x.clone(), String::new())).collect();
                        r.insert(t.key.clone(), "MADE_BY_MISTAKE".into());
                        state.tables.entry(t.name.clone()).or_default().push(r);
                    }
                    "app_no_call" => log.push(log_line(log.len() + 1, name, &c.groups["tool"], &[], None)),
                    _ => log.push(log_line(log.len() + 1, name, &c.groups["tool"], &[(c.groups["arg"].clone(), value_text(c, swap, per))], None)),
                }
            }
            write_state(&root, name, &state, &log)?;
        }
        Ok(())
    }

    /// The states of the apps when the action script of the reference runs with the wrong input of a trap taken.
    /// A wrong action replaces the reference action of the same tool and the same first argument, or else comes after
    /// the script. Each argument whose text is a right value of a check the trap owns takes the wrong value instead.
    /// Every call must hold, since a trap catches a wrong action that is valid. Design issue 3.
    pub(crate) fn replay_wrong(&self, seed: &Seed, subs: &[(String, String)], wrong: Option<crate::grammar::Action>)
                               -> Result<BTreeMap<String, (crate::apps::State, Vec<crate::json::Json>)>, String> {
        use crate::apps::*;
        let mut states: BTreeMap<String, (State, Vec<crate::json::Json>)> =
            self.runs.iter().map(|(n, r)| (n.clone(), (r.2.clone(), Vec::new()))).collect();
        let mut script: Vec<crate::grammar::Action> = Vec::new();
        let mut used = false;
        for line in &seed.actions {
            let mut a = crate::grammar::parse_action(line)?;
            if let Some(w) = &wrong {
                if !used && w.app == a.app && w.tool == a.tool && w.args.first().map(|x| &x.1) == a.args.first().map(|x| &x.1) {
                    script.push(w.clone());
                    used = true;
                    continue;
                }
            }
            for (_, v) in a.args.iter_mut() {
                if let Some((_, to)) = subs.iter().find(|(from, _)| from == v) {
                    *v = to.clone();
                }
            }
            script.push(a);
        }
        if let (Some(w), false) = (&wrong, used) {
            script.push(w.clone());
        }
        for (i, a) in script.iter().enumerate() {
            let (_, spec, ..) = self.runs.get(&a.app).ok_or_else(|| format!("the wrong action {} names the app {}, which the seed lacks", i + 1, a.app))?;
            let (state, log) = states.get_mut(&a.app).expect("a state of each app");
            let got = call(spec, state, &a.tool, &a.args);
            log.push(log_line(log.len() + 1, &a.app, &a.tool, &a.args, got.as_ref().err().map(String::as_str)));
            if let Err(e) = got {
                return Err(format!("call {} of the wrong script does not hold, since {}. A trap catches a wrong action that is valid", i + 1, e));
            }
        }
        Ok(states)
    }

    /// The apps of a reply folder, with the states a replay gave.
    pub(crate) fn put_states(&self, dir: &Path, states: &BTreeMap<String, (crate::apps::State, Vec<crate::json::Json>)>) -> Result<(), String> {
        use crate::apps::*;
        let root = dir.join(REPLY_APPS);
        for (name, (text, _, start, ..)) in &self.runs {
            let d = root.join(name);
            std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
            std::fs::write(d.join(SPEC), text).map_err(|e| e.to_string())?;
            std::fs::write(d.join(START), canonical(&start.to_json())).map_err(|e| e.to_string())?;
            if let Some((state, log)) = states.get(name) {
                write_state(&root, name, state, log)?;
            }
        }
        Ok(())
    }

    /// The part of GUIDE.txt that names each app and its tools.
    pub(crate) fn guide(&self) -> String {
        let mut out = String::new();
        for (name, (_, spec, ..)) in &self.runs {
            out.push_str(&format!("\nThis task uses the app {}, {}. Its records are not in the files. Reach them only through its tools, each called as {}.TOOL with its arguments. A tool that sets or makes a record changes the app, and the grader reads the app as you leave it. A page of list or find shows up to {} records, and more is true when there is a next page.\n", name, spec.title, name, crate::apps::PAGE));
            for tool in &spec.tools {
                let table = spec.table(&tool.table).expect("a validated spec");
                let args = match tool.kind.as_str() {
                    "list" => "page, optional".to_string(),
                    "find" => format!("1 or more of {}, each an exact value, and page, optional", tool.fields.join(", ")),
                    "get" => table.key.clone(),
                    "set" => format!("{}, and 1 or more of {}", table.key, tool.fields.join(", ")),
                    _ => tool.fields.join(", "),
                };
                out.push_str(&format!("* {}.{}. {} Arguments. {}.\n", name, tool.name, tool.about, args));
            }
        }
        out
    }
}

pub fn build(snapshot: &Path, seed: &Seed, w: &Worked, out: &Path) -> Result<(), String> {
    let surf = out.join(SURFACE);
    surface::build_with_forms(snapshot, &seed.checks, seed.request.as_deref(), &seed.forms, &surf)?;
    // The apps. Their source files leave the surface, so the solver reaches their records only through the tools.
    // Design issue 3.
    let apps = Apps::load(snapshot, seed)?;
    for rel in apps.sources(snapshot) {
        let _ = std::fs::remove_file(surf.join(&rel));
    }
    if !apps.runs.is_empty() {
        let g = surf.join(surface::GUIDE);
        // A value may sit only in an app, since its source files leave the surface. Design issue 88.
        let mut text = surface::apps_wording(&std::fs::read_to_string(&g).map_err(|e| e.to_string())?);
        text.push_str(&apps.guide());
        // The form of each app field a check reads, with the closed set of values of a column where the spec gives
        // one. Design issues 55 and 88.
        let specs: Vec<&crate::apps::Spec> = apps.runs.values().map(|r| &r.1).collect();
        text.push_str(&surface::app_forms_text(&seed.checks, &specs));
        // The limit of each guard on an app record. Design issue 70.
        text.push_str(&surface::app_keep_text(&seed.checks));
        surface::write_detached(&g, text.as_bytes()).map_err(|e| e.to_string())?;
        for (name, (spec_text, _, start, ..)) in &apps.runs {
            let d = out.join(crate::apps::APPS).join(name);
            surface::write_detached(&d.join(crate::apps::SPEC), spec_text.as_bytes()).map_err(|e| e.to_string())?;
            surface::write_detached(&d.join(crate::apps::START), canonical(&start.to_json()).as_bytes()).map_err(|e| e.to_string())?;
        }
    }
    let hashes = unchanged_hashes(&surf, &seed.checks);
    let draft = Json::Obj(vec![
        ("seed".into(), Json::Str(seed.id.clone())),
        ("snapshot".into(), Json::Str(seed.snapshot.clone())),
        ("checks".into(), Json::Arr(seed.checks.iter().map(|c| Json::Str(format!("{}. {}", c.number.unwrap_or(0), c.text))).collect())),
        ("hashes".into(), Json::Obj(hashes.into_iter().map(|(k, v)| (k, Json::Str(v))).collect())),
        ("contract_version".into(), Json::Num(crate::CONTRACT_VERSION.to_string())),
    ]);
    write(out, DRAFT, canonical(&draft).as_bytes()).map_err(|e| e.to_string())?;
    let reference = out.join(REFERENCE);
    copy_dir(&surf, &reference).map_err(|e| e.to_string())?;
    write_reply(&reference, &seed.checks, &BTreeMap::new())?;
    if !apps.runs.is_empty() {
        apps.put(&reference, false)?;
        // The reference reply with every app as it started. It must fail a check of an app. Design issue 3.
        let untouched = out.join(UNTOUCHED);
        copy_dir(&surf, &untouched).map_err(|e| e.to_string())?;
        write_reply(&untouched, &seed.checks, &BTreeMap::new())?;
        apps.put(&untouched, true)?;
    }
    // Each reply folder of a trap holds the apps too, at the end of the reference, with each app check the reply sets
    // written into its record. Design issue 3.
    for (i, t) in w.traps.iter().enumerate() {
        // An app trap replays the action script of the reference with its wrong input taken. Design issue 3.
        let app_trap = !apps.runs.is_empty() && crate::seed::is_app_trap(seed, &seed.traps[i], &t.owns);
        let wrong_action = crate::grammar::parse_action(seed.traps[i].wrong_input.trim()).ok();
        let put = |dir: &Path, checks: &[Check], swap: &BTreeMap<String, String>, per: &CheckSwap, guard: Option<&Check>| -> Result<(), String> {
            if apps.runs.is_empty() {
                return Ok(());
            }
            if app_trap {
                let mut subs = Vec::new();
                for c in checks.iter().filter(|c| (c.primitive == "app_record" || c.primitive == "app_new_record") && t.owns.contains(&c.number.unwrap_or(0))) {
                    let right = seed.checks.iter().find(|x| x.number == c.number).map(|x| value_text(x, &BTreeMap::new(), &CheckSwap::new())).unwrap_or_default();
                    let wrong = value_text(c, swap, per);
                    if right != wrong {
                        subs.push((right, wrong));
                    }
                }
                let states = apps.replay_wrong(seed, &subs, wrong_action.clone()).map_err(|e| format!("trap {} fails, since {}", t.index, e))?;
                return apps.put_states(dir, &states);
            }
            let set: Vec<&Check> = checks.iter().collect();
            apps.put_with(dir, false, &set, swap, per, guard)
        };
        let dir = out.join(WRONG).join(format!("trap_{}", t.index));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        match t.kind.as_str() {
            "number" => {
                let (swap, per) = wrong_swap(seed, w, i);
                write_reply_per(&dir, Some(&surf), &seed.checks, &swap, &per)?;
                put(&dir, &seed.checks, &swap, &per, None)?
            }
            "set" => {
                // The reference reply with the decoy added, then 1 reply for each right item left out. Each fails.
                // Design issue 2.
                for n in &t.owns {
                    let Some(c) = seed.checks.iter().find(|c| c.number == Some(*n)) else { continue };
                    let values = crate::seed::set_trap_values(&c.groups["value"], &seed.traps[i].wrong_answer);
                    for (k, v) in values.iter().enumerate() {
                        let d = if k == 0 { dir.clone() } else { out.join(WRONG).join(format!("trap_{}_drop_{}", t.index, k)) };
                        if k > 0 {
                            std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
                        }
                        let mut checks = seed.checks.clone();
                        if let Some(x) = checks.iter_mut().find(|x| x.number == Some(*n)) {
                            x.groups.insert("value".into(), v.clone());
                        }
                        write_reply_overlay(&d, &surf, &checks, &BTreeMap::new())?;
                        put(&d, &checks, &BTreeMap::new(), &CheckSwap::new(), None)?;
                    }
                }
            }
            "unit" => {
                // The reference reply with the value in the wrong unit fails. The right value in each other unit of
                // its kind passes. Design issue 2.
                let mut checks = seed.checks.clone();
                for n in &t.owns {
                    if let Some(c) = checks.iter_mut().find(|c| c.number == Some(*n)) {
                        c.groups.insert("value".into(), seed.traps[i].wrong_answer.clone());
                    }
                }
                write_reply_overlay(&dir, &surf, &checks, &BTreeMap::new())?;
                put(&dir, &checks, &BTreeMap::new(), &CheckSwap::new(), None)?;
                for n in &t.owns {
                    let Some(c) = seed.checks.iter().find(|c| c.number == Some(*n)) else { continue };
                    for (unit, v) in crate::seed::unit_trap_values(&c.groups["value"]) {
                        let d = out.join(EQUIVALENT).join(format!("trap_{}_{}", t.index, unit));
                        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
                        let mut checks = seed.checks.clone();
                        if let Some(x) = checks.iter_mut().find(|x| x.number == Some(*n)) {
                            x.groups.insert("value".into(), v);
                        }
                        write_reply_overlay(&d, &surf, &checks, &BTreeMap::new())?;
                        put(&d, &checks, &BTreeMap::new(), &CheckSwap::new(), None)?;
                    }
                }
            }
            "value" => {
                // The reference reply with the field of the check set to the wrong value. Design issue 31.
                let mut checks = seed.checks.clone();
                for n in &t.owns {
                    if let Some(c) = checks.iter_mut().find(|c| c.number == Some(*n)) {
                        c.groups.insert("value".into(), seed.traps[i].wrong_answer.clone());
                    }
                }
                write_reply_overlay(&dir, &surf, &checks, &BTreeMap::new())?;
                put(&dir, &checks, &BTreeMap::new(), &CheckSwap::new(), None)?
            }
            _ => {
                write_reply_overlay(&dir, &surf, &seed.checks, &BTreeMap::new())?;
                let mut app_guard = None;
                for n in &t.owns {
                    if let Some(c) = seed.checks.iter().find(|c| c.number == Some(*n)) {
                        if c.groups.contains_key("app") {
                            app_guard = Some(c);
                        } else {
                            break_guard(&dir, Some(&surf), c)?;
                        }
                    }
                }
                put(&dir, &seed.checks, &BTreeMap::new(), &CheckSwap::new(), app_guard)?;
            }
        }
    }
    let files = crate::seed::snapshot_reader(snapshot);
    crate::floor::build_floor(out, &surf, seed, w, &files)?;
    write(out, crate::gate::SEED_JSON, canonical(&crate::seed::seed_json(seed, w)).as_bytes()).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("factory_build_{}_{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn checks(lines: &[&str]) -> Vec<Check> {
        let (c, bad) = crate::grammar::parse_checks(lines);
        assert!(bad.is_empty(), "{:?}", bad);
        c
    }

    const LINES: [&str; 4] = [
        "1. Row VX2024N0031 of late.csv in world/lab has days_late 4.",
        "2. Row VX2024N0029 of late.csv in world/lab has band \"High\".",
        "3. Row VX2024N0029 of late.csv in world/lab has days_late 12.5.",
        "4. Row VX2024N0031 of late.csv in world/lab has owners the set \"E1001\", \"E1002\".",
    ];

    #[test]
    fn a_reply_writes_1_row_for_each_key_in_the_order_of_the_checks() {
        let dir = tmp("rows");
        let c = checks(&LINES);
        write_reply(&dir, &c, &BTreeMap::new()).unwrap();
        let text = std::fs::read_to_string(dir.join("world/lab/late.csv")).unwrap();
        assert_eq!(text, "id,days_late,band,owners\nVX2024N0031,4,,\"the set \"\"E1001\"\", \"\"E1002\"\"\"\nVX2024N0029,12.5,High,\n");
        // The reply passes each check, and the blank cells of other columns do not fail it.
        assert!(crate::grade::grade(&c, &BTreeMap::new(), &dir).pass());
        // A number swap reaches a cell of a table.
        let dir2 = tmp("swap");
        write_reply(&dir2, &c, &BTreeMap::from([("12.5".to_string(), "13.0".to_string())])).unwrap();
        let v = crate::grade::grade(&c, &BTreeMap::new(), &dir2);
        assert_eq!(v.checks.iter().map(|x| x.pass).collect::<Vec<_>>(), vec![true, true, false, true]);
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&dir2);
    }

    #[test]
    fn a_value_trap_on_a_table_check_writes_its_wrong_value() {
        // As build does for a value trap. The value of the check it owns is set to the wrong value.
        let dir = tmp("value_trap");
        let right = checks(&LINES);
        let mut c = right.clone();
        c[1].groups.insert("value".into(), "\"Low\"".into());
        write_reply(&dir, &c, &BTreeMap::new()).unwrap();
        let text = std::fs::read_to_string(dir.join("world/lab/late.csv")).unwrap();
        assert!(text.contains("VX2024N0029,12.5,Low,"), "{}", text);
        let v = crate::grade::grade(&right, &BTreeMap::new(), &dir);
        assert_eq!(v.checks.iter().map(|x| x.pass).collect::<Vec<_>>(), vec![true, false, true, true]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A seed of 2 checks of the same value 14, from 2 steps that read each other not at all. The trap is on S2.
    fn tied_seed(step_column: bool) -> (Seed, Worked) {
        let settled = if step_column {
            "| Check | File | Step |\n| --- | --- | --- |\n| 1 | world/a/t.csv | S1 |\n| 2 | world/a/t.csv | S2 |\n| 3 | world/a/t.csv | S3 |\n"
        } else {
            "| Check | File |\n| --- | --- |\n| 1 | world/a/t.csv |\n| 2 | world/a/t.csv |\n| 3 | world/a/t.csv |\n"
        };
        let text = format!("# CHM001 Tie\n\nSnapshot. S01\nSchema. 19\n\n## Traps\n| Trap | Where it lives | Kind | Step or check | Wrong input | Wrong answer |\n| --- | --- | --- | --- | --- | --- |\n| The old count of r2 | world/a/t.csv | number | S2 | world/a/t.csv row r2 column y | 24 |\n\n## Checks\n1. Field first in w.csv in world/a is 14.\n2. Field second in w.csv in world/a is 14.\n3. Field total in w.csv in world/a is 28.\n\n## Settled by\n{}\n## Working\n| Step | Op | Inputs | Value |\n| --- | --- | --- | --- |\n| S1 | read | world/a/t.csv row r1 column x | 14 |\n| S2 | read | world/a/t.csv row r2 column x | 14 |\n| S3 | add | S1, S2 | 28 |\n", settled);
        let seed = Seed::parse("seeds/S01/CHM001.md", &text).unwrap();
        let files = |rel: &str| (rel == "world/a/t.csv").then(|| "id,x,y\nr1,14,10\nr2,14,10\n".to_string());
        let w = crate::seed::work(&seed, &files).unwrap();
        (seed, w)
    }

    fn wrong_sheet(seed: &Seed, w: &Worked, name: &str) -> String {
        let dir = tmp(name);
        let (swap, per) = wrong_swap(seed, w, 0);
        write_reply_per(&dir, None, &seed.checks, &swap, &per).unwrap();
        let text = std::fs::read_to_string(dir.join("world/a/w.csv")).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        text
    }

    #[test]
    fn a_check_that_names_its_step_is_owned_and_swapped_alone() {
        let (seed, w) = tied_seed(true);
        assert_eq!(seed.check_steps.get(&2).map(String::as_str), Some("S2"));
        // The trap on S2 owns only check 2 and the total, not check 1 of the same value.
        assert_eq!(w.traps[0].owns, vec![2, 3]);
        assert!(w.traps[0].problem.is_none(), "{:?}", w.traps[0].problem);
        // Its wrong reply changes only check 2 and the total.
        assert_eq!(wrong_sheet(&seed, &w, "named"), "field,value\nfirst,14\nsecond,10\ntotal,24\n");
        // seed.json carries the step of each check that names one, and reads it back.
        let j = crate::seed::seed_json(&seed, &w);
        let back = Seed::from_json(&j).unwrap();
        assert_eq!(back.check_steps, seed.check_steps);
    }

    #[test]
    fn a_seed_without_the_column_step_keeps_the_value_tie() {
        let (seed, w) = tied_seed(false);
        assert!(seed.check_steps.is_empty());
        // As before. Both checks of 14 tie by value, so the trap owns both and swaps both.
        assert_eq!(w.traps[0].owns, vec![1, 2, 3]);
        assert_eq!(wrong_sheet(&seed, &w, "unnamed"), "field,value\nfirst,10\nsecond,10\ntotal,24\n");
        // seed.json has no key step, so its bytes are as before.
        let j = crate::seed::seed_json(&seed, &w);
        assert!(j.get("checks").unwrap().as_arr().iter().all(|c| c.get("step").is_none()));
    }

    /// The part Forms reaches GUIDE.txt through seed.json. Design issue 93.
    #[test]
    fn a_form_note_goes_through_seed_json_to_the_guide() {
        let (plain, w) = tied_seed(false);
        let text = format!("{}\n## Forms\n| Field | Form |\n| --- | --- |\n| total | the first count plus the second, so it is never negative |\n",
                           "# CHM001 Tie\n\nSnapshot. S01\nSchema. 20\n\n## Checks\n1. Field first in w.csv in world/a is 14.\n2. Field second in w.csv in world/a is 14.\n3. Field total in w.csv in world/a is 28.\n");
        let seed = Seed::parse("seeds/S01/CHM001.md", &text).unwrap();
        assert_eq!(seed.forms.get("total").map(String::as_str), Some("the first count plus the second, so it is never negative"));
        let mut with = plain.clone();
        with.forms = seed.forms.clone();
        let j = crate::seed::seed_json(&with, &w);
        let checks = j.get("checks").unwrap().as_arr();
        assert_eq!(checks[2].get("form_note").and_then(Json::as_str), Some("the first count plus the second, so it is never negative"));
        assert!(checks[0].get("form_note").is_none());
        assert_eq!(Seed::from_json(&j).unwrap().forms, with.forms);
        // A seed without the part gives seed.json without the key, so its bytes are as before.
        assert!(crate::seed::seed_json(&plain, &w).get("checks").unwrap().as_arr().iter().all(|c| c.get("form_note").is_none()));
        let snap = tmp("forms_snap");
        std::fs::write(snap.join("manifest.csv"), "path,department,kind,description\n").unwrap();
        let out = tmp("forms_out");
        let _ = std::fs::remove_dir_all(&out);
        surface::build_with_forms(&snap, &with.checks, None, &with.forms, &out).unwrap();
        let guide = std::fs::read_to_string(out.join(surface::GUIDE)).unwrap();
        assert!(guide.contains("  * total is a whole number, written as digits alone, without a unit, a currency sign, or a comma. The first count plus the second, so it is never negative.\n"), "{}", guide);
        assert!(guide.contains("  * first is a whole number, written as digits alone, without a unit, a currency sign, or a comma.\n"), "{}", guide);
        let _ = std::fs::remove_dir_all(&snap);
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn a_named_step_must_hold_the_value_of_its_check() {
        let (seed, _) = tied_seed(true);
        let mut bad = seed.clone();
        bad.check_steps.insert(1, "S3".into());
        let files = |rel: &str| (rel == "world/a/t.csv").then(|| "id,x,y\nr1,14,10\nr2,14,10\n".to_string());
        let err = crate::seed::work(&bad, &files).unwrap_err();
        assert!(err.contains("check 1 names the step S3, which does not hold a number of the check"), "{}", err);
        bad.check_steps.insert(1, "S9".into());
        assert!(crate::seed::work(&bad, &files).unwrap_err().contains("is not a step of the Working table"));
    }
}
