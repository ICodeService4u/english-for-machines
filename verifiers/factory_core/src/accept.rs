//! Accepted, the last state of a verifier, and grade. ops/aqc_patch2.md, parts 4 and 9.
//!
//! accept takes a Hardened verifier and the review records. It checks each claim on the surface. A fail whose claims
//! hold blocks the task. A fail whose claims do not hold is advice. A pass counts only when its claims cover each file
//! its criterion names and each one holds. Each criterion needs a pass that counts.
//!
//! The task folder holds verifier.json, the surface, and the reference reply. Accepted::load reads it back. It checks
//! the record, the digests of the surface and the reference, and grades the reference again. grade takes only an
//! Accepted verifier.
//!
//! Code outside this module can not make an Accepted verifier by hand.
//!
//! ```compile_fail
//! let a = factory_core::accept::Accepted { checks: Vec::new(), hashes: Default::default(), record: factory_core::json::Json::Null };
//! ```
//!
//! Nor can it grade with a Draft.
//!
//! ```compile_fail
//! fn f(d: &factory_core::gate::Draft, w: &std::path::Path) { factory_core::accept::grade(d, w); }
//! ```
//!
//! Nor can it grade with a Hardened verifier that has not passed review.
//!
//! ```compile_fail
//! fn f(h: &factory_core::gate::Hardened, w: &std::path::Path) { factory_core::accept::grade(h, w); }
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use crate::build::{REFERENCE, SURFACE};
use crate::evidence::{holds, parse_claim};
use crate::gate::Hardened;
use crate::grade::Verdict;
use crate::grammar::{parse_checks, Check};
use crate::json::{canonical, parse, Json};
use crate::review::{Names, CRITERIA, STUB};
use crate::sha256;
use crate::surface::{copy_dir, digest};

/// The file of an Accepted verifier, in its task folder.
pub const VERIFIER: &str = "verifier.json";

/// A verifier that passed every gate and the review. Only this module makes one.
pub struct Accepted {
    checks: Vec<Check>,
    hashes: BTreeMap<String, String>,
    record: Json,
}

fn s(v: &str) -> Json {
    Json::Str(v.to_string())
}

fn text(j: &Json, key: &str) -> String {
    j.get(key).and_then(Json::as_str).unwrap_or("").to_string()
}

struct Judged {
    hits: Vec<String>,
    advice: Vec<String>,
    counted: Vec<(String, String)>,
}

/// Judge the review records against the files of the surface.
fn judge(h: &Hardened, seed: &Json, reviews: &Json) -> Judged {
    let surface = h.bundle().join(SURFACE);
    let files = |rel: &str| -> Option<String> {
        if rel.split('/').any(|p| p == ".." || p.is_empty()) {
            return None;
        }
        std::fs::read_to_string(surface.join(rel)).ok()
    };
    let names = Names::of(seed, h.bundle());
    let mut j = Judged { hits: Vec::new(), advice: Vec::new(), counted: Vec::new() };
    let records = reviews.get("reviews").map(|r| r.as_arr().to_vec()).unwrap_or_default();
    for (id, _) in CRITERIA {
        let mut counted = None;
        let mut why = "no record judges it".to_string();
        for r in &records {
            let round = match r.get("round") { Some(Json::Num(n)) => n.clone(), _ => "unnumbered".to_string() };
            if text(r, "model") != STUB {
                j.hits.push(format!("review round {} names the model {}, but real models are off", round, text(r, "model")));
                continue;
            }
            if text(r, "read_sha256") != h.surface_digest() {
                why = format!("review round {} read another surface", round);
                continue;
            }
            let Some(c) = r.get("criteria").and_then(|cs| cs.as_arr().iter().find(|c| text(c, "id") == id).cloned()) else { continue };
            let claims: Vec<String> = c.get("evidence").map(|e| e.as_arr().iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
            let parsed: Vec<(String, Option<crate::evidence::Claim>)> = claims.iter().map(|x| (x.clone(), parse_claim(x))).collect();
            let holding: Vec<&String> = parsed.iter().filter(|(_, p)| p.as_ref().is_some_and(|p| holds(p, &files))).map(|(t, _)| t).collect();
            match text(&c, "verdict").as_str() {
                "fail" if !holding.is_empty() => {
                    j.hits.push(format!("review round {} fails the criterion {}, and its claim holds. {}", round, id, holding[0]));
                }
                "fail" => j.advice.push(format!("review round {} fails the criterion {}, but none of its claims hold, so it is advice", round, id)),
                "pass" => {
                    if let Some((t, _)) = parsed.iter().find(|(_, p)| p.is_none()) {
                        why = format!("review round {} cites a claim that matches no form. {}", round, t);
                    } else if let Some((t, _)) = parsed.iter().find(|(t, _)| !holding.contains(&t)) {
                        why = format!("review round {} cites a claim that does not hold. {}", round, t);
                    } else if let Some(f) = names.files(id).iter().find(|f| !parsed.iter().any(|(_, p)| p.as_ref().is_some_and(|p| cites(p, f)))) {
                        why = format!("review round {} cites nothing in {}", round, f);
                    } else if id == "traps" && !names.trap_cells.iter().all(|(w, _)| parsed.iter().any(|(_, p)| p.as_ref().is_some_and(|p| p.form == "row" && same_cell(p, w)))) {
                        why = format!("review round {} does not cite a row for the wrong input of each number trap", round);
                    } else {
                        counted = Some(round.clone());
                    }
                }
                v => why = format!("review round {} gives the verdict {}, not pass or fail", round, v),
            }
        }
        match counted {
            Some(round) => j.counted.push((id.to_string(), round)),
            None => j.hits.push(format!("the criterion {} waits for a sound review, since {}", id, why)),
        }
    }
    j
}

fn cites(c: &crate::evidence::Claim, file: &str) -> bool {
    ["path", "pa", "pb"].iter().any(|k| c.parts.get(*k).map(String::as_str) == Some(file))
}

fn same_cell(c: &crate::evidence::Claim, (path, key, column): &(String, String, String)) -> bool {
    c.parts.get("path") == Some(path) && c.parts.get("key") == Some(key) && c.parts.get("column") == Some(column)
}

/// accept. Writes the task folder to out, with verifier.json, the surface, and the reference reply.
pub fn accept(h: Hardened, reviews: &Json, out: &Path) -> Result<Accepted, Vec<String>> {
    let seed_text = std::fs::read_to_string(h.bundle().join(crate::gate::SEED_JSON)).map_err(|e| vec![e.to_string()])?;
    let seed = parse(&seed_text).map_err(|e| vec![e])?;
    let j = judge(&h, &seed, reviews);
    if !j.hits.is_empty() {
        return Err(j.hits);
    }
    let rec = h.record();
    let mut fields: Vec<(String, Json)> = rec.as_obj().iter().filter(|(k, _)| k != "state").cloned().collect();
    fields.push(("state".into(), s("Accepted")));
    fields.push(("hardened_sha256".into(), s(&sha256::hex(canonical(rec).as_bytes()))));
    fields.push(("reviews_sha256".into(), s(&sha256::hex(canonical(reviews).as_bytes()))));
    fields.push(("review".into(), Json::Obj(j.counted.iter().map(|(c, r)| (c.clone(), Json::Num(r.clone()))).collect())));
    fields.push(("advice".into(), Json::Arr(j.advice.iter().map(|a| s(a)).collect())));
    let record = Json::Obj(fields);
    let _ = std::fs::remove_dir_all(out);
    let io = |e: std::io::Error| vec![e.to_string()];
    copy_dir(&h.bundle().join(SURFACE), &out.join(SURFACE)).map_err(io)?;
    copy_dir(&h.bundle().join(REFERENCE), &out.join(REFERENCE)).map_err(io)?;
    // The spec and the start state of each app, outside the surface. Design issue 3.
    if h.bundle().join(crate::apps::APPS).is_dir() {
        copy_dir(&h.bundle().join(crate::apps::APPS), &out.join(crate::apps::APPS)).map_err(io)?;
    }
    crate::surface::write_detached(&out.join(VERIFIER), canonical(&record).as_bytes()).map_err(io)?;
    Ok(Accepted { checks: h.checks().to_vec(), hashes: h.hashes().clone(), record })
}

impl Accepted {
    /// An Accepted verifier, read back from its task folder.
    pub fn load(task: &Path) -> Result<Accepted, Vec<String>> {
        let p = task.join(VERIFIER);
        let raw = std::fs::read_to_string(&p).map_err(|e| vec![format!("{} can not be read, {}", p.display(), e)])?;
        let record = parse(&raw).map_err(|e| vec![format!("{} is not JSON, {}", p.display(), e)])?;
        let mut hits = Vec::new();
        if text(&record, "state") != "Accepted" {
            hits.push(format!("{} is not an Accepted verifier", p.display()));
        }
        if record.get("contract_version") != Some(&Json::Num(crate::CONTRACT_VERSION.to_string())) {
            hits.push(format!("{} meets another contract version than {}", p.display(), crate::CONTRACT_VERSION));
        }
        for (key, dir) in [("surface_sha256", SURFACE), ("reference_sha256", REFERENCE)] {
            if text(&record, key) != digest(&task.join(dir)) {
                hits.push(format!("the folder {} differs from its {} in {}", dir, key, p.display()));
            }
        }
        let lines: Vec<String> = record.get("checks").map(|c| c.as_arr().iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let (checks, bad) = parse_checks(&refs);
        hits.extend(bad.iter().map(|(l, why)| format!("the check {} can not be read, since {}", l, why)));
        if checks.is_empty() {
            hits.push(format!("{} does not hold a check", p.display()));
        }
        let hashes = record.get("hashes").map(|h| h.as_obj().iter().filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string()))).collect()).unwrap_or_default();
        if !hits.is_empty() {
            return Err(hits);
        }
        let a = Accepted { checks, hashes, record };
        let v = grade(&a, &task.join(REFERENCE));
        if !v.pass() {
            return Err(v.checks.iter().filter(|c| !c.pass).map(|c| format!("the reference reply fails check {}, since {}", c.id, c.reason)).collect());
        }
        Ok(a)
    }

    pub fn record(&self) -> &Json {
        &self.record
    }
}

/// Grade a work folder with an Accepted verifier.
pub fn grade(a: &Accepted, work: &Path) -> Verdict {
    crate::grade::grade(&a.checks, &a.hashes, work)
}

/// Grade a work folder whose apps ran from the task folder, with their states in states. An app without a state in
/// states is read as it started. Design issue 3.
pub fn grade_apps(a: &Accepted, task: &Path, work: &Path, states: &Path) -> Verdict {
    let w = crate::grade::Work::open_with(work, &task.join(crate::apps::APPS), states);
    crate::grade::grade_work(&a.checks, &a.hashes, &w)
}
