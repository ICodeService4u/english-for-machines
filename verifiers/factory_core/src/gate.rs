//! The gates and the typestate chain of a verifier. ops/aqc_patch2.md, parts 4 and 7.
//!
//! A verifier moves from Draft to Bound to Proven to TrapProven to Hardened. Each step takes the state before it by
//! value and gives the next one or the list of hits. The fields of each state are private to this module, so code
//! outside it can not make a state any other way, and only Draft is read from files.
//!
//! Code outside this module can not make a Hardened verifier by hand.
//!
//! ```compile_fail
//! let h = factory_core::gate::Hardened { draft: todo!(), surface_digest: String::new(), record: todo!() };
//! ```
//!
//! Nor can it change the checks of a Proven verifier.
//!
//! ```compile_fail
//! fn f(p: &mut factory_core::gate::Proven) { p.draft.checks.clear(); }
//! ```
//!
//! Nor can it skip a gate.
//!
//! ```compile_fail
//! fn f(d: factory_core::gate::Draft) -> factory_core::gate::Proven { d.prove() }
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::build::{DRAFT, EQUIVALENT, FLOOR, REFERENCE, SURFACE, WRONG};
use crate::draw::states_as_fact;
use crate::grade::{grade, grade_overlay};
use crate::grammar::{parse_checks, Check};
use crate::json::{parse, Json};
use crate::re::Regex;
use crate::surface::{self, digest, files_under};

pub const SEED_JSON: &str = "seed.json";
/// The bar of the brief. The traps live in at least this many files.
pub const MIN_TRAP_FILES: usize = 2;
/// The bar of the brief. The Working table has at least this many steps. The Owner may change it.
pub const MIN_STEPS: usize = 3;

#[derive(Clone, Debug)]
struct TrapInfo {
    n: u32,
    kind: String,
    /// The words of the trap, its cell Trap in the seed.
    fact: String,
    lives: String,
    step_or_check: String,
    wrong_input: String,
    owns: Vec<u32>,
    wrong_answer: String,
    settles: String,
    problem: Option<String>,
}

#[derive(Clone, Debug)]
struct DraftData {
    seed: String,
    snapshot: String,
    checks: Vec<Check>,
    hashes: BTreeMap<String, String>,
    traps: Vec<TrapInfo>,
    answer: String,
    sources: BTreeSet<String>,
    request: Option<String>,
    n_steps: usize,
    /// The inputs of each step of the Working table, by its name, so a trap that names a step names its records.
    step_inputs: BTreeMap<String, String>,
    bundle: PathBuf,
}

/// Each part of a wrong input as a record. A part that names a step of the Working table, like S3, gives the step and
/// the inputs it reads. Design issue 54.
pub fn input_records(wrong_input: &str, steps: &BTreeMap<String, String>) -> Vec<String> {
    // An action is 1 record, whatever commas its arguments hold. Design issue 69.
    let w = wrong_input.trim();
    if w.starts_with("Call ") {
        return vec![w.to_string()];
    }
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for p in record_parts(w) {
        records_of(&p, steps, &mut seen, &mut out);
    }
    out
}

/// True when a part of a wrong input starts a record of its own, a step like S3, a number, a path of world or of an
/// app, or an action.
fn starts_record(part: &str) -> bool {
    let step = part.len() > 1 && part.starts_with('S') && part[1..].bytes().all(|c| c.is_ascii_digit());
    step || crate::dec::Dec::parse(part).is_some() || part.starts_with("world/") || part.starts_with("app/") || part.starts_with("Call ")
}

/// The parts of a wrong input, split at each comma and space outside quotes. A part that does not start a record of
/// its own belongs to the record before it, so a record with words that quote its file, like world/clients/readme.md,
/// where the head keeps the files, stays whole. Design issue 82.
fn record_parts(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in crate::working::split_inputs(text).into_iter().filter(|p| !p.is_empty()) {
        // The last of a list of records, like world/a.csv, world/b.csv, and world/c.csv, is a record of its own.
        let p = match p.strip_prefix("and ") {
            Some(rest) if starts_record(rest) => rest.to_string(),
            _ => p,
        };
        match out.last_mut() {
            Some(last) if !starts_record(&p) => {
                last.push_str(", ");
                last.push_str(&p);
            }
            _ => out.push(p),
        }
    }
    out
}

/// The records a part of a wrong input rests on. A step of the Working table gives the records of its own inputs,
/// down the chain of steps until each is a world file, an app record, or a quote, so a step label never ends the
/// trail. Design issue 69.
fn records_of(part: &str, steps: &BTreeMap<String, String>, seen: &mut std::collections::BTreeSet<String>,
              out: &mut Vec<String>) {
    match steps.get(part) {
        Some(inputs) => {
            if !seen.insert(part.to_string()) {
                return;
            }
            for q in record_parts(inputs) {
                records_of(&q, steps, seen, out);
            }
        }
        None => {
            if !out.iter().any(|x| x == part) {
                out.push(part.to_string());
            }
        }
    }
}

/// A verifier as the builder wrote it. Its checks can change only here.
pub struct Draft {
    draft: DraftData,
}

pub struct Bound {
    draft: DraftData,
    surface_digest: String,
}

pub struct Proven {
    draft: DraftData,
    surface_digest: String,
}

pub struct TrapProven {
    draft: DraftData,
    surface_digest: String,
    traps: Vec<Json>,
}

pub struct Hardened {
    draft: DraftData,
    surface_digest: String,
    record: Json,
}

fn s(v: &str) -> Json {
    Json::Str(v.to_string())
}

fn read_json(p: &Path) -> Result<Json, String> {
    let text = std::fs::read_to_string(p).map_err(|e| format!("{} can not be read, {}", p.display(), e))?;
    parse(&text).map_err(|e| format!("{} is not JSON, {}", p.display(), e))
}

/// True for a small count, a whole number from 0 to 99 in any written form, like 4, 4.0, or 14.00. The leak scan of
/// the world skips it. Design issue 23.
pub fn small_count(v: &str) -> bool {
    let Some(d) = crate::dec::Dec::parse(v) else { return false };
    let plain = d.to_plain();
    let whole = if plain.contains('.') { plain.trim_end_matches('0').trim_end_matches('.').to_string() } else { plain };
    !whole.is_empty() && whole.len() <= 2 && whole.bytes().all(|b| b.is_ascii_digit())
}

fn world_paths(text: &str) -> Vec<String> {
    let re = Regex::new(r"world/[A-Za-z0-9_][A-Za-z0-9_./\-]*[A-Za-z0-9_]").expect("world path");
    let c: Vec<char> = text.chars().collect();
    re.find_all(&c).iter().map(|m| m.as_string()).collect()
}

impl DraftData {
    /// True when the value is the answer, as a number.
    fn answer_is(&self, v: &str) -> bool {
        match (crate::dec::Dec::parse(&self.answer), crate::dec::Dec::parse(v)) {
            (Some(a), Some(b)) => a.eq_value(&b),
            _ => self.answer == v,
        }
    }
}

impl Draft {
    /// The draft of a bundle that build wrote.
    pub fn load(bundle: &Path) -> Result<Draft, String> {
        let draft = read_json(&bundle.join(DRAFT))?;
        let seed = read_json(&bundle.join(SEED_JSON))?;
        let lines: Vec<String> = draft.get("checks").map(|c| c.as_arr().iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let (checks, bad) = parse_checks(&refs);
        if let Some((line, why)) = bad.first() {
            return Err(format!("the check {} can not be read, since {}", line, why));
        }
        let hashes = draft.get("hashes").map(|h| h.as_obj().iter().filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string()))).collect()).unwrap_or_default();
        let text = |t: &Json, k: &str| t.get(k).and_then(Json::as_str).unwrap_or("").to_string();
        let traps = seed.get("traps").map(|t| t.as_arr().iter().map(|t| TrapInfo {
            n: t.get("n").and_then(|n| if let Json::Num(x) = n { x.parse().ok() } else { None }).unwrap_or(0),
            kind: text(t, "kind"),
            fact: text(t, "fact"),
            lives: text(t, "lives"),
            step_or_check: text(t, "step_or_check"),
            wrong_input: text(t, "wrong_input"),
            owns: t.get("owns").map(|o| o.as_arr().iter().filter_map(|x| if let Json::Num(v) = x { v.parse().ok() } else { None }).collect()).unwrap_or_default(),
            wrong_answer: t.get("wrong_answer").and_then(Json::as_str).unwrap_or("").to_string(),
            settles: t.get("settled_by").and_then(Json::as_str).unwrap_or("").to_string(),
            problem: t.get("problem").and_then(Json::as_str).map(str::to_string),
        }).collect()).unwrap_or_default();
        let answer = seed.get("answer").and_then(|a| a.get("value")).and_then(Json::as_str).unwrap_or("").to_string();
        let sources = seed.get("steps").map(|st| st.as_arr().iter()
            .flat_map(|x| crate::working::step_paths(x.get("op").and_then(Json::as_str).unwrap_or(""), x.get("inputs").and_then(Json::as_str).unwrap_or(""))).collect()).unwrap_or_default();
        Ok(Draft { draft: DraftData {
            seed: draft.get("seed").and_then(Json::as_str).unwrap_or("").to_string(),
            snapshot: draft.get("snapshot").and_then(Json::as_str).unwrap_or("").to_string(),
            checks, hashes, traps, answer, sources, bundle: bundle.to_path_buf(),
            request: seed.get("request").and_then(Json::as_str).map(str::to_string),
            n_steps: seed.get("steps").map_or(0, |s| s.as_arr().len()),
            step_inputs: seed.get("steps").map(|st| st.as_arr().iter().filter_map(|x| Some((
                x.get("name").and_then(Json::as_str)?.to_string(),
                x.get("inputs").and_then(Json::as_str).unwrap_or("").to_string())))
                .collect()).unwrap_or_default(),
        } })
    }

    /// Bound. The hash of the surface, every path a check names, the evidence of each trap, and the leak scan.
    pub fn bind(self) -> Result<Bound, Vec<String>> {
        let d = self.draft;
        let surf = d.bundle.join(SURFACE);
        let mut hits = Vec::new();
        let sheets = surface::worksheets(&d.checks);
        let tabs = surface::tables(&d.checks);
        // The paths of world files the checks name. A table is never one of them.
        let named: BTreeSet<&String> = d.checks.iter().filter(|c| matches!(c.primitive, "csv_cell" | "file_unchanged")).map(|c| &c.groups["path"]).collect();
        for c in &d.checks {
            let g = &c.groups;
            match c.primitive {
                "csv_field" => {
                    let p = format!("{}/{}", g["folder"], g["name"]);
                    if !sheets.contains_key(&p) || !surf.join(&p).is_file() {
                        hits.push(format!("check {} names the worksheet {}, which the surface lacks", c.number.unwrap_or(0), p));
                    }
                }
                // A table the solver makes. The surface holds it blank, with only its header row, so a file there with
                // any other bytes is a world file. Design issue 92.
                "csv_table" => {
                    let n = c.number.unwrap_or(0);
                    let p = format!("{}/{}", g["folder"], g["name"]);
                    if g["column"] == surface::TABLE_ID {
                        hits.push(format!("check {} names the column {} of the table {}, which holds the ID of each row", n, surface::TABLE_ID, p));
                    } else if sheets.contains_key(&p) {
                        hits.push(format!("check {} names the table {}, which is also a worksheet", n, p));
                    } else if !tabs.contains_key(&p) || !surf.join(&p).is_file() {
                        hits.push(format!("check {} names the table {}, which the surface lacks", n, p));
                    } else if named.contains(&p)
                        || std::fs::read(surf.join(&p)).ok() != Some(surface::csv_text(&[surface::table_header(&tabs[&p])]).into_bytes()) {
                        hits.push(format!("check {} names the table {}, which is a world file", n, p));
                    }
                }
                "csv_cell" | "file_unchanged" => {
                    if !surf.join(&g["path"]).is_file() {
                        hits.push(format!("check {} names {}, which is not on the surface", c.number.unwrap_or(0), g["path"]));
                    }
                }
                "file_absent" => {
                    if !surf.join(&g["folder"]).is_dir() {
                        hits.push(format!("check {} names the folder {}, which is not on the surface", c.number.unwrap_or(0), g["folder"]));
                    } else if surf.join(&g["folder"]).join(&g["name"]).exists() {
                        hits.push(format!("check {} forbids {} in {}, which is on the surface already", c.number.unwrap_or(0), g["name"], g["folder"]));
                    }
                }
                _ => {}
            }
        }
        // A trap may live in a source file of an app, which the solver reads through the tools. Design issue 3.
        let app_specs: Vec<crate::apps::Spec> = std::fs::read_dir(d.bundle.join(crate::apps::APPS)).map(|rd| rd.flatten()
            .filter_map(|e| std::fs::read_to_string(e.path().join(crate::apps::SPEC)).ok())
            .filter_map(|s| crate::apps::Spec::parse(&s).ok()).collect()).unwrap_or_default();
        let in_app = |p: &str| app_specs.iter().any(|s| s.tables.iter().any(|t| t.sources.iter().any(|src| crate::apps::source_matches(src, p))));
        for t in &d.traps {
            for p in world_paths(&t.lives) {
                if !surf.join(&p).is_file() && !in_app(&p) {
                    hits.push(format!("trap {} lives in {}, which is not on the surface", t.n, p));
                }
            }
        }
        // The leak scan. No file states the answer or a wrong answer, apart from the files a step reads or quotes. A
        // wrong answer may sit in a file its own trap lives in, since stating it there is the trap. The values a
        // worksheet expects along the way are not scanned. On a real world a small number like 26 hours sits in
        // dates and other facts by chance, so a scan of them would reject sound seeds. A value that is only a part of a date or a time
        // does not count, so an answer like 13 days is not found in 2024/12/13. Design issue 16.
        // A small count, a whole number from 0 to 99, is not scanned in the world either. It sits in dozens of world
        // files by chance, so a scan of it finds only noise, and a seed whose answer is a vendor, a list, or a date
        // with a count like 1 or 4 would fail. The request is still scanned for it, and the floor still proves that
        // each check catches a wrong reply. Design issue 23.
        let mut values: BTreeSet<String> = BTreeSet::new();
        if !d.answer.is_empty() && !small_count(&d.answer) {
            values.insert(d.answer.clone());
        }
        values.extend(d.traps.iter().filter(|t| t.kind == "number" && !t.wrong_answer.is_empty() && !small_count(&t.wrong_answer)).map(|t| t.wrong_answer.clone()));
        // A file that hands the solver the answer in another unit of its kind states the answer too, like 9000 s for
        // an answer of 2.5 h. The scan reads the converted value as written to the places of the check and up to 3
        // more. Design issue 2.
        for c in &d.checks {
            if let Some(crate::grammar::Value::Quantity(n, unit, _)) = c.value() {
                if !d.answer_is(&n.to_plain()) {
                    continue;
                }
                let places = if n.exp < 0 { -n.exp } else { 0 };
                for u in crate::units::equivalents(&unit).iter().skip(1) {
                    let Some(v) = crate::units::convert(&n, &unit, u.name) else { continue };
                    for p in places..=places + 3 {
                        let text = v.round_half_up(p).to_plain();
                        if !small_count(&text) && !text.trim_start_matches('-').trim_start_matches(['0', '.']).is_empty() {
                            values.insert(text);
                        }
                    }
                }
            }
        }
        let own_file = |v: &String, rel: &String| {
            !d.answer_is(v) && d.traps.iter().any(|t| (t.kind == "number" && &t.wrong_answer == v || t.kind == "unit") && world_paths(&t.lives).contains(rel))
        };
        for rel in files_under(&surf) {
            if !rel.starts_with("world/") || d.sources.contains(&rel) || sheets.contains_key(&rel) || tabs.contains_key(&rel) {
                continue;
            }
            let Ok(text) = std::fs::read_to_string(surf.join(&rel)) else { continue };
            for v in &values {
                if !own_file(v, &rel) && states_as_fact(&text, v) {
                    hits.push(format!("{} states {}, which a solver must work out", rel, v));
                }
            }
        }
        // The records of each app are on the desk too, behind its tools. Its start state may not state the answer,
        // unless a step reads a file the app comes from. Design issue 3.
        if let Ok(rd) = std::fs::read_dir(d.bundle.join(crate::apps::APPS)) {
            let mut dirs: Vec<std::path::PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
            dirs.sort();
            for dir in dirs {
                let name = dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let Some(spec) = std::fs::read_to_string(dir.join(crate::apps::SPEC)).ok().and_then(|s| crate::apps::Spec::parse(&s).ok()) else {
                    hits.push(format!("the app {} has no sound spec in the bundle", name));
                    continue;
                };
                let read = d.sources.iter().any(|src| spec.tables.iter().any(|t| t.sources.iter().any(|pat| crate::apps::source_matches(pat, src))));
                if read {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(dir.join(crate::apps::START)) else { continue };
                for v in &values {
                    if states_as_fact(&text, v) {
                        hits.push(format!("the app {} shows {}, which a solver must work out", name, v));
                    }
                }
            }
        }
        if hits.is_empty() {
            let surface_digest = digest(&surf);
            Ok(Bound { draft: d, surface_digest })
        } else {
            Err(hits)
        }
    }
}

impl Bound {
    /// Proven. The reference reply passes every check.
    pub fn prove(self) -> Result<Proven, Vec<String>> {
        let v = grade(&self.draft.checks, &self.draft.hashes, &self.draft.bundle.join(REFERENCE));
        let mut hits: Vec<String> = v.checks.iter().filter(|c| !c.pass).map(|c| format!("the reference reply fails check {}, since {}", c.id, c.reason)).collect();
        // An app left as it started must fail a check of an app, or the checks do not read what the solver did there.
        // Design issue 3.
        let untouched = self.draft.bundle.join(crate::build::UNTOUCHED);
        if untouched.is_dir() {
            let u = grade(&self.draft.checks, &self.draft.hashes, &untouched);
            // The limit of the records of the apps is not a check of what the solver did there, and an untouched app
            // always meets it. Design issue 87.
            if !u.checks.iter().any(|c| !c.pass && c.primitive.starts_with("app_") && c.primitive != crate::grade::APP_LIMIT) {
                hits.push("the reply that leaves every app as it started passes every check of an app".into());
            }
        }
        if hits.is_empty() {
            Ok(Proven { draft: self.draft, surface_digest: self.surface_digest })
        } else {
            Err(hits)
        }
    }
}

impl Proven {
    /// TrapProven. Each wrong reply fails a check its trap owns, and each number trap gives its wrong answer.
    pub fn prove_traps(self) -> Result<TrapProven, Vec<String>> {
        let surf = self.draft.bundle.join(SURFACE);
        let mut hits = Vec::new();
        let mut out = Vec::new();
        for t in &self.draft.traps {
            if let Some(p) = &t.problem {
                hits.push(format!("trap {} fails, since {}", t.n, p));
                continue;
            }
            if t.owns.is_empty() {
                hits.push(format!("trap {} does not own a check, so a check can not catch it", t.n));
                continue;
            }
            let dir = self.draft.bundle.join(WRONG).join(format!("trap_{}", t.n));
            let v = grade_overlay(&self.draft.checks, &self.draft.hashes, &dir, &surf);
            let failed: Vec<u32> = v.checks.iter().filter(|c| !c.pass && t.owns.contains(&c.id)).map(|c| c.id).collect();
            if failed.is_empty() {
                hits.push(format!("the wrong reply of trap {} passes every check the trap owns", t.n));
            }
            // A set trap also proves that a reply that leaves out a right item fails. A unit trap proves that the
            // right value in each other unit of its kind passes. Design issue 2.
            let under = |root: &Path, lead: &str| -> Vec<std::path::PathBuf> {
                let mut v: Vec<std::path::PathBuf> = std::fs::read_dir(root).map(|d| d.flatten().map(|e| e.path())
                    .filter(|p| p.is_dir() && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(lead))).collect()).unwrap_or_default();
                v.sort();
                v
            };
            if t.kind == "set" {
                for d in under(&self.draft.bundle.join(WRONG), &format!("trap_{}_drop_", t.n)) {
                    let v = grade_overlay(&self.draft.checks, &self.draft.hashes, &d, &surf);
                    if !v.checks.iter().any(|c| !c.pass && t.owns.contains(&c.id)) {
                        hits.push(format!("the reply of trap {} that leaves out a right item, {}, passes every check the trap owns", t.n,
                                          d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
                    }
                }
            }
            if t.kind == "unit" {
                for d in under(&self.draft.bundle.join(EQUIVALENT), &format!("trap_{}_", t.n)) {
                    let v = grade_overlay(&self.draft.checks, &self.draft.hashes, &d, &surf);
                    for c in v.checks.iter().filter(|c| !c.pass) {
                        hits.push(format!("the right value of trap {} in an equivalent unit, {}, fails check {}, since {}", t.n,
                                          d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), c.id, c.reason));
                    }
                }
            }
            // Each trap records what it is, as the seed writes it in its Traps table, so an audit of a task reads the
            // trap from verifier.json alone. Design issue 93.
            out.push(Json::Obj(vec![
                ("n".into(), Json::Num(t.n.to_string())),
                ("kind".into(), s(&t.kind)),
                ("fact".into(), s(&t.fact)),
                ("where".into(), s(&t.lives)),
                ("step_or_check".into(), s(&t.step_or_check)),
                ("wrong_input".into(), s(&t.wrong_input)),
                // Each part of the wrong input as a record, with a step of the Working table given as the inputs it
                // reads, so an audit reads the records a trap rests on, never a bare label like S3. Design issue 54.
                ("wrong_input_records".into(), Json::Arr(input_records(&t.wrong_input, &self.draft.step_inputs).into_iter().map(|x| s(&x)).collect())),
                ("wrong_answer".into(), s(&t.wrong_answer)),
                ("settled_by".into(), if t.settles.is_empty() { Json::Null } else { s(&t.settles) }),
                ("owns".into(), Json::Arr(t.owns.iter().map(|n| Json::Num(n.to_string())).collect())),
                ("caught_by".into(), Json::Arr(failed.iter().map(|n| Json::Num(n.to_string())).collect())),
            ]));
        }
        if hits.is_empty() {
            Ok(TrapProven { draft: self.draft, surface_digest: self.surface_digest, traps: out })
        } else {
            Err(hits)
        }
    }
}

impl TrapProven {
    /// Hardened. Each reply of the difficulty floor fails at least 1 check.
    pub fn harden(self) -> Result<Hardened, Vec<String>> {
        let floor = self.draft.bundle.join(FLOOR);
        let surf = self.draft.bundle.join(SURFACE);
        let mut names: Vec<String> = std::fs::read_dir(&floor).map(|d| d.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
        names.sort();
        let mut hits = Vec::new();
        let mut floor_out = Vec::new();
        for name in &names {
            let v = if name == "shortcut_empty" {
                grade(&self.draft.checks, &self.draft.hashes, &floor.join(name))
            } else {
                grade_overlay(&self.draft.checks, &self.draft.hashes, &floor.join(name), &surf)
            };
            if v.pass() {
                hits.push(format!("the floor reply {} passes every check, so the task is too easy", name));
            }
            floor_out.push(Json::Obj(vec![
                ("reply".into(), s(name)),
                ("failed".into(), Json::Arr(v.checks.iter().filter(|c| !c.pass).map(|c| Json::Num(c.id.to_string())).collect())),
            ]));
        }
        // The bar of the brief.
        let d = &self.draft;
        let trap_files: BTreeSet<String> = d.traps.iter().flat_map(|t| world_paths(&t.lives)).collect();
        if trap_files.len() < MIN_TRAP_FILES {
            hits.push(format!("the traps live in {} file, but they need at least {}", trap_files.len(), MIN_TRAP_FILES));
        }
        if d.n_steps < MIN_STEPS {
            hits.push(format!("the Working table has {} steps, but it needs at least {}", d.n_steps, MIN_STEPS));
        }
        if let Some(req) = &d.request {
            let text = std::fs::read_to_string(d.bundle.join(SURFACE).join(req)).unwrap_or_default();
            let mut stated: Vec<&String> = vec![&d.answer];
            stated.extend(d.traps.iter().filter(|t| t.kind == "number").map(|t| &t.wrong_answer));
            for v in stated.into_iter().filter(|v| !v.is_empty()) {
                if states_as_fact(&text, v) {
                    hits.push(format!("the request {} states {}", req, v));
                }
            }
        } else {
            hits.push("the seed does not name a request file".to_string());
        }
        if !hits.is_empty() {
            return Err(hits);
        }
        let record = Json::Obj(vec![
            ("state".into(), s("Hardened")),
            ("seed".into(), s(&d.seed)),
            ("snapshot".into(), s(&d.snapshot)),
            ("contract_version".into(), Json::Num(crate::CONTRACT_VERSION.to_string())),
            ("surface_sha256".into(), s(&self.surface_digest)),
            ("reference_sha256".into(), s(&digest(&d.bundle.join(REFERENCE)))),
            ("checks".into(), Json::Arr(d.checks.iter().map(|c| s(&format!("{}. {}", c.number.unwrap_or(0), c.text))).collect())),
            ("hashes".into(), Json::Obj(d.hashes.iter().map(|(k, v)| (k.clone(), s(v))).collect())),
            ("traps".into(), Json::Arr(self.traps.clone())),
            ("floor".into(), Json::Arr(floor_out)),
        ]);
        Ok(Hardened { draft: self.draft, surface_digest: self.surface_digest, record })
    }
}

impl Hardened {
    /// The record of Hardened, as canonical JSON.
    pub fn record(&self) -> &Json {
        &self.record
    }

    pub fn checks(&self) -> &[Check] {
        &self.draft.checks
    }

    pub fn surface_digest(&self) -> &str {
        &self.surface_digest
    }

    pub fn hashes(&self) -> &BTreeMap<String, String> {
        &self.draft.hashes
    }

    pub fn bundle(&self) -> &Path {
        &self.draft.bundle
    }

    /// The Hardened verifier of a bundle, read back from the record gate wrote. It runs every gate again on the bundle,
    /// and the record it gives must equal the one on disk, byte for byte.
    pub fn load(bundle: &Path, record: &Path) -> Result<Hardened, Vec<String>> {
        let kept = std::fs::read_to_string(record).map_err(|e| vec![format!("{} can not be read, {}", record.display(), e)])?;
        let h = gate(bundle)?;
        if crate::json::canonical(h.record()) != kept {
            return Err(vec![format!("{} differs from the record the gates give now", record.display())]);
        }
        Ok(h)
    }
}

/// Run the chain from Draft to Hardened on a bundle.
pub fn gate(bundle: &Path) -> Result<Hardened, Vec<String>> {
    fn tag(gate: &'static str) -> impl Fn(Vec<String>) -> Vec<String> {
        move |hits| hits.into_iter().map(|h| format!("The gate {}. {}", gate, h)).collect()
    }
    let d = Draft::load(bundle).map_err(|e| vec![format!("The gate Draft. {}", e)])?;
    d.bind().map_err(tag("Bound"))?.prove().map_err(tag("Proven"))?.prove_traps().map_err(tag("TrapProven"))?.harden().map_err(tag("Hardened"))
}

#[cfg(test)]
mod records_tests {
    use super::*;

    #[test]
    fn a_step_label_is_followed_to_its_records() {
        let steps: BTreeMap<String, String> = [
            ("S1", "world/lab/a.csv where kind is \"P1\""),
            ("S2", "world/lab/b.csv row K1 column n"),
            ("S3", "S1, S2"),
            ("S4", "S3, S1"),
        ].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        assert_eq!(input_records("S4", &steps),
                   vec!["world/lab/a.csv where kind is \"P1\"".to_string(), "world/lab/b.csv row K1 column n".to_string()]);
        assert_eq!(input_records("world/lab/c.md \"a quote\", S2", &steps),
                   vec!["world/lab/c.md \"a quote\"".to_string(), "world/lab/b.csv row K1 column n".to_string()]);
        let call = "Call lims.set_sample with sample_id \"SM0001\", status \"approved\".";
        assert_eq!(input_records(call, &steps), vec![call.to_string()]);
        for r in input_records("S4", &steps) {
            assert!(!steps.contains_key(&r), "{} is a step label", r);
        }
    }

    /// A record with words that quote its file is 1 record, whatever commas the words hold. Design issue 82.
    #[test]
    fn a_quoted_record_stays_whole() {
        let steps: BTreeMap<String, String> = [("S1", "world/lab/b.csv row K1 column n")].iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let quote = "world/clients/readme.md, where Corvin Haldestrop, head of client services, keeps the client files";
        assert_eq!(input_records(quote, &steps), vec![quote.to_string()]);
        assert_eq!(input_records(&format!("{}, S1", quote), &steps), vec![quote.to_string(), "world/lab/b.csv row K1 column n".to_string()]);
        assert_eq!(input_records("world/a.csv row r1 column x, world/b.csv row r2 column y", &steps),
                   vec!["world/a.csv row r1 column x".to_string(), "world/b.csv row r2 column y".to_string()]);
        // A number and the last record of a list after the word and are records of their own.
        assert_eq!(input_records("S1, 0", &steps), vec!["world/lab/b.csv row K1 column n".to_string(), "0".to_string()]);
        assert_eq!(input_records("world/a.csv, world/b.csv, and world/c.csv, where kind is \"P1\"", &steps),
                   vec!["world/a.csv".to_string(), "world/b.csv".to_string(), "world/c.csv, where kind is \"P1\"".to_string()]);
    }
}
