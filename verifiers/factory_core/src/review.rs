//! The review records. ops/aqc_patch2.md, part 9, and ops/aqc_plan.md, the part Model review.
//!
//! Real models are off, so the reviewer is the stub. It writes each record in its full form, with the verdict that code
//! gives and the claims that prove it, so the path for real models needs no new format. accept checks every claim on
//! the files again, so a record counts only where code proves it.

use std::collections::BTreeSet;
use std::path::Path;

use crate::build::SURFACE;
use crate::evidence::file_line;
use crate::gate::SEED_JSON;
use crate::json::{parse, Json};
use crate::re::Regex;
use crate::surface::digest;

/// The model of every record while real models are off.
pub const STUB: &str = "stub";
/// The id of the prompt of the stub review.
pub const PROMPT: &str = "stub_review_1";
/// The file the review writes.
pub const REVIEWS: &str = "reviews.json";

/// Each criterion a review judges, with what it names. A pass counts only when its claims cover each file it names.
pub const CRITERIA: [(&str, &str); 3] = [
    ("request", "The request is on the surface, in the file the seed names."),
    ("evidence_trail", "Each file of the evidence trail is on the surface."),
    ("traps", "Each trap lives where the seed says, and each number trap reads a cell that differs from the right one."),
];

/// The world paths a text names.
pub fn world_paths(text: &str) -> Vec<String> {
    let re = Regex::new(r"world/[A-Za-z0-9_][A-Za-z0-9_./\-]*[A-Za-z0-9_]").expect("world path");
    let c: Vec<char> = text.chars().collect();
    re.find_all(&c).iter().map(|m| m.as_string()).collect()
}

/// A read of the Working table, as path, key, and column.
pub fn read_parts(input: &str) -> Option<(String, String, String)> {
    let re = Regex::new(r"^(?P<path>world/\S+) row (?P<key>.+?) column (?P<column>[A-Za-z_][A-Za-z0-9_]*)$").expect("read");
    let c: Vec<char> = input.trim().chars().collect();
    let m = re.match_whole(&c)?;
    Some((m.name("path")?, m.name("key")?, m.name("column")?))
}

fn s(v: &str) -> Json {
    Json::Str(v.to_string())
}

fn str_list(j: &Json, key: &str) -> Vec<String> {
    j.get(key).map(|a| a.as_arr().iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

/// What each criterion names, from seed.json. The files each must cover, and for traps the cells of the reads.
pub struct Names {
    pub request: Vec<String>,
    pub trail: Vec<String>,
    pub trap_files: Vec<String>,
    /// For each number trap, the cell of its wrong input and the cell of the read it replaces.
    pub trap_cells: Vec<((String, String, String), Option<(String, String, String)>)>,
}

/// The sources of the apps a bundle holds, from bundle/apps/APP/spec.json. Design issue 38.
fn app_sources(bundle: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let Ok(dir) = std::fs::read_dir(bundle.join(crate::apps::APPS)) else { return out };
    let mut dirs: Vec<_> = dir.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    dirs.sort();
    for d in dirs {
        let Ok(text) = std::fs::read_to_string(d.join(crate::apps::SPEC)) else { continue };
        let Ok(spec) = crate::apps::Spec::parse(&text) else { continue };
        for t in &spec.tables {
            out.extend(t.sources.iter().cloned());
        }
    }
    out
}

/// True when a path is off the surface by design, since an app holds its records. That is a table of an app,
/// app/APP/TABLE.csv, or a world file that a source of an app of the bundle matches. The solver reaches those
/// records only through the tools, so the review cites no line of them from the surface. Design issue 38.
fn held_by_app(sources: &[String], rel: &str) -> bool {
    rel.starts_with("app/") || sources.iter().any(|s| crate::apps::source_matches(s, rel))
}

impl Names {
    /// What each criterion names, leaving out each path an app of the bundle holds. Design issue 38.
    pub fn of(seed: &Json, bundle: &Path) -> Names {
        let mut names = Names::of_seed(seed);
        let sources = app_sources(bundle);
        names.trail.retain(|f| !held_by_app(&sources, f));
        names.trap_files.retain(|f| !held_by_app(&sources, f));
        names.trap_cells.retain(|(w, _)| !held_by_app(&sources, &w.0));
        for (_, r) in names.trap_cells.iter_mut() {
            if r.as_ref().is_some_and(|r| held_by_app(&sources, &r.0)) {
                *r = None;
            }
        }
        names
    }

    fn of_seed(seed: &Json) -> Names {
        let request = seed.get("request").and_then(Json::as_str).map(|r| vec![r.to_string()]).unwrap_or_default();
        let trail = str_list(seed, "trail");
        let mut files = BTreeSet::new();
        let mut cells = Vec::new();
        let steps = seed.get("steps").map(|x| x.as_arr().to_vec()).unwrap_or_default();
        for t in seed.get("traps").map(|x| x.as_arr().to_vec()).unwrap_or_default() {
            files.extend(world_paths(t.get("lives").and_then(Json::as_str).unwrap_or("")));
            if t.get("kind").and_then(Json::as_str) == Some("number") {
                // A wrong input of more than 1 input, like the 2 reads of a step days, is not 1 cell.
                let one = t.get("wrong_input").and_then(Json::as_str).filter(|w| crate::working::split_inputs(w).len() == 1);
                if let Some(wrong) = one.and_then(read_parts) {
                    let step = t.get("step_or_check").and_then(Json::as_str).unwrap_or("");
                    let right = steps.iter().find(|x| x.get("name").and_then(Json::as_str) == Some(step))
                        .filter(|x| x.get("op").and_then(Json::as_str) == Some("read"))
                        .and_then(|x| x.get("inputs").and_then(Json::as_str)).and_then(read_parts);
                    cells.push((wrong, right));
                }
            }
        }
        Names { request, trail, trap_files: files.into_iter().collect(), trap_cells: cells }
    }

    /// The files a criterion names.
    pub fn files(&self, criterion: &str) -> &[String] {
        match criterion {
            "request" => &self.request,
            "evidence_trail" => &self.trail,
            _ => &self.trap_files,
        }
    }
}

fn first_line_claim(surface: &Path, rel: &str) -> String {
    let text = std::fs::read_to_string(surface.join(rel)).unwrap_or_default();
    file_line(rel, 1, text.split('\n').next().unwrap_or(""))
}

fn cell(surface: &Path, (path, key, column): &(String, String, String)) -> Option<String> {
    let files = |rel: &str| std::fs::read_to_string(surface.join(rel)).ok();
    crate::working::read_cell(&files, path, key, column).ok().map(|d| d.to_plain())
}

/// The claims the stub cites for a criterion.
fn claims(surface: &Path, names: &Names, criterion: &str) -> Vec<String> {
    let mut out: Vec<String> = names.files(criterion).iter().map(|f| first_line_claim(surface, f)).collect();
    if criterion == "traps" {
        for (wrong, right) in &names.trap_cells {
            let Some(w) = cell(surface, wrong) else { continue };
            out.push(format!("Row {} of {} has {} {}.", wrong.1, wrong.0, wrong.2, w));
            if let Some(r) = right.as_ref().and_then(|r| cell(surface, r).map(|v| (r, v))) {
                out.push(format!("{} in {} differs from {} in {}.", w, wrong.0, r.1, r.0 .0));
            }
        }
    }
    out
}

/// The stub review of a bundle, round 1, as the file reviews.json holds it.
pub fn stub_review(bundle: &Path) -> Result<Json, String> {
    let text = std::fs::read_to_string(bundle.join(SEED_JSON)).map_err(|e| format!("{} can not be read, {}", SEED_JSON, e))?;
    let seed = parse(&text).map_err(|e| format!("{} is not JSON, {}", SEED_JSON, e))?;
    let surface = bundle.join(SURFACE);
    let names = Names::of(&seed, bundle);
    let criteria = CRITERIA.iter().map(|(id, _)| Json::Obj(vec![
        ("id".into(), s(id)),
        ("verdict".into(), s("pass")),
        ("evidence".into(), Json::Arr(claims(&surface, &names, id).iter().map(|c| s(c)).collect())),
    ])).collect();
    let record = Json::Obj(vec![
        ("round".into(), Json::Num("1".into())),
        ("read_sha256".into(), s(&digest(&surface))),
        ("prompt".into(), s(PROMPT)),
        ("model".into(), s(STUB)),
        ("criteria".into(), Json::Arr(criteria)),
    ]);
    Ok(Json::Obj(vec![("reviews".into(), Json::Arr(vec![record]))]))
}
