//! Tiers of a seed, the hardening ladder. ops/hardening_spec.md is the spec.
//!
//! Agents write each tier, seed by seed. The core never makes one. It builds the world of a tier from its snapshot and
//! its overlay, and proves that a tier is harder than the tier below it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::json::Json;
use crate::surface::{copy_dir, csv_text, files_under, manifest_paths};
use crate::working::csv_rows;

/// The most tiers of 1 seed, tier 1 included.
pub const MAX_TIERS: u32 = 5;

/// A way a tier is made harder. The list is closed. Each use matches every case.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Move {
    HideMethod,
    IndirectRequest,
    StaleCopy,
    ExtraSource,
    CrossMonth,
}

impl Move {
    pub const ALL: [Move; 5] = [Move::HideMethod, Move::IndirectRequest, Move::StaleCopy, Move::ExtraSource, Move::CrossMonth];

    pub fn name(self) -> &'static str {
        match self {
            Move::HideMethod => "HideMethod",
            Move::IndirectRequest => "IndirectRequest",
            Move::StaleCopy => "StaleCopy",
            Move::ExtraSource => "ExtraSource",
            Move::CrossMonth => "CrossMonth",
        }
    }

    pub fn parse(text: &str) -> Option<Move> {
        Move::ALL.into_iter().find(|m| m.name() == text.trim())
    }

    /// True when the move must add a trap of the tier.
    pub fn adds_trap(self) -> bool {
        match self {
            Move::HideMethod | Move::IndirectRequest => false,
            Move::StaleCopy | Move::ExtraSource | Move::CrossMonth => true,
        }
    }

    /// What the move does, for the report and the factory guide.
    pub fn what(self) -> &'static str {
        match self {
            Move::HideMethod => "The request states the goal in the sender's own terms, never the steps.",
            Move::IndirectRequest => "The request is a kind other than an email, like a committee list or a client escalation.",
            Move::StaleCopy => "An older or draft copy of a source holds a different value.",
            Move::ExtraSource => "A second plausible source disagrees, and only a rule or a date settles it.",
            Move::CrossMonth => "The answer needs the records of more than 1 month.",
        }
    }
}

/// The tier lines of a seed. tier_of is the seed it is a tier of, and moves the names on its line Moves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TierLines {
    pub tier_of: Option<String>,
    pub moves: Vec<String>,
}

pub fn tier_lines(text: &str) -> TierLines {
    let mut out = TierLines::default();
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("Tier of. ") {
            out.tier_of = Some(v.trim().trim_end_matches('.').to_string());
        } else if let Some(v) = line.strip_prefix("Moves. ") {
            out.moves = v.trim().trim_end_matches('.').split(',').map(|m| m.trim().to_string()).filter(|m| !m.is_empty()).collect();
        }
    }
    out
}

/// The number of a tier from the name of its seed file, like 2 for CHM004_T2.md, or 1 for CHM004.md.
pub fn tier_number(seed_file: &Path) -> Option<u32> {
    let stem = seed_file.file_stem()?.to_string_lossy().into_owned();
    match stem.split_once("_T") {
        Some((_, n)) => n.parse().ok().filter(|n| *n >= 2),
        None => Some(1),
    }
}

/// The overlay folder of a tier seed file, like seeds/S06/tiers/CHM004_T2/world for seeds/S06/tiers/CHM004_T2.md.
pub fn overlay_dir(seed_file: &Path) -> PathBuf {
    seed_file.with_extension("").join("world")
}

/// A world file name of letters, digits, underscores, and dots, ending in .md, .csv, or .txt.
fn name_ok(name: &str) -> bool {
    let ext_ok = [".md", ".csv", ".txt"].iter().any(|e| name.len() > e.len() && name.ends_with(e));
    let chars_ok = name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
    ext_ok && chars_ok && !name.starts_with('.') && !name.contains("..")
}

fn department_of(path: &str) -> String {
    path.split('/').nth(1).unwrap_or("").to_string()
}

/// The world of a tier, the snapshot with the overlay of the tier on top, written to out as a snapshot folder. The
/// overlay may add a world file the snapshot lacks, or replace the request file. Each added file gets a row of the
/// manifest, and an added CSV gets its column specs from the tables.csv of the tier. Err with each hit.
pub fn overlay(snapshot: &Path, seed_file: &Path, request: Option<&str>, out: &Path) -> Result<Vec<String>, Vec<String>> {
    let mut hits = Vec::new();
    let _ = std::fs::remove_dir_all(out);
    copy_dir(snapshot, out).map_err(|e| vec![e.to_string()])?;
    let dir = overlay_dir(seed_file);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let world: BTreeSet<String> = manifest_paths(snapshot).into_iter().collect();
    let specs_path = seed_file.with_extension("").join("tables.csv");
    let specs = csv_rows(&std::fs::read_to_string(&specs_path).unwrap_or_default());
    let spec_head = specs.first().cloned().unwrap_or_default();
    let mut added = Vec::new();
    let app_specs: Vec<crate::apps::Spec> = crate::apps::load_specs(&crate::apps::specs_dir(snapshot)).map(|m| m.into_values().collect()).unwrap_or_default();
    for rel in files_under(&dir) {
        let path = format!("world/{}", rel);
        let name = rel.rsplit('/').next().unwrap_or("");
        if !name_ok(name) {
            hits.push(format!("{} must be an md, csv, or txt file named with letters, digits, underscores, and dots", path));
            continue;
        }
        // A tier may also replace a source file of an app, to add or change its records, with the same columns, so
        // its specs in tables.csv still hold. Design issue 3, the clarification of the Owner.
        let app_source = app_specs.iter().any(|s| s.tables.iter().any(|t| t.sources.iter().any(|src| crate::apps::source_matches(src, &path))));
        if world.contains(&path) && Some(path.as_str()) != request {
            if !app_source {
                hits.push(format!("{} is a world file of the snapshot. An overlay replaces only the request of its tier, or a source file of an app, and adds the rest", path));
                continue;
            }
            let head = |p: &Path| csv_rows(&std::fs::read_to_string(p).unwrap_or_default()).into_iter().next().unwrap_or_default();
            if head(&dir.join(&rel)) != head(&snapshot.join(&path)) {
                hits.push(format!("{} replaces a source file of an app, so it keeps the columns of the snapshot file", path));
                continue;
            }
        } else if path.ends_with(".csv") {
            let header = csv_rows(&std::fs::read_to_string(dir.join(&rel)).unwrap_or_default()).into_iter().next().unwrap_or_default();
            let pi = spec_head.iter().position(|h| h == "path");
            let ci = spec_head.iter().position(|h| h == "column");
            let listed: BTreeSet<String> = specs.iter().skip(1)
                .filter(|r| pi.and_then(|i| r.get(i)).map(String::as_str) == Some(path.as_str()))
                .filter_map(|r| ci.and_then(|i| r.get(i)).cloned())
                .collect();
            let lacking: Vec<&String> = header.iter().filter(|c| !listed.contains(*c)).collect();
            if !lacking.is_empty() {
                hits.push(format!("{} needs a spec in the tables.csv of its tier for the columns {}", path,
                                  lacking.iter().map(|c| c.as_str()).collect::<Vec<_>>().join(", ")));
                continue;
            }
        }
        let bytes = std::fs::read(dir.join(&rel)).map_err(|e| vec![e.to_string()])?;
        let dest = out.join(&path);
        crate::surface::write_detached(&dest, &bytes).map_err(|e| vec![e.to_string()])?;
        if !world.contains(&path) {
            added.push(path);
        }
    }
    if !hits.is_empty() {
        return Err(hits);
    }
    // The manifest and tables.csv of the snapshot gain the added files, so every check of the factory sees them.
    if !added.is_empty() {
        let man = out.join("manifest.csv");
        let mut rows = csv_rows(&std::fs::read_to_string(&man).unwrap_or_default());
        for path in &added {
            let kind = if path.ends_with(".csv") { "data" } else if path.starts_with("world/inbox/") { "message" } else { "document" };
            rows.push(vec![path.clone(), department_of(path), kind.to_string(), "A file of the overlay of the tier".to_string()]);
        }
        crate::surface::write_detached(&man, csv_text(&rows).as_bytes()).map_err(|e| vec![e.to_string()])?;
        if specs.len() > 1 {
            let tables = out.join("tables.csv");
            let mut trows = csv_rows(&std::fs::read_to_string(&tables).unwrap_or_default());
            let head = trows.first().cloned().unwrap_or_default();
            for r in specs.iter().skip(1) {
                let mut row = Vec::new();
                for h in &head {
                    row.push(spec_head.iter().position(|x| x == h).and_then(|i| r.get(i)).cloned().unwrap_or_default());
                }
                trows.push(row);
            }
            crate::surface::write_detached(&tables, csv_text(&trows).as_bytes()).map_err(|e| vec![e.to_string()])?;
        }
    }
    Ok(added)
}

/// The identity of a trap of a seed.json, its kind, its step or check, and its wrong input. A trap of a tier is new
/// when its identity differs from that of every trap of the tier below.
fn trap_keys(seed: &Json) -> Vec<(String, String, String, String)> {
    seed.get("traps").map(|t| t.as_arr().iter().map(|x| {
        let f = |k: &str| x.get(k).and_then(Json::as_str).unwrap_or("").to_string();
        (f("kind"), f("step_or_check"), f("wrong_input"), f("fact"))
    }).collect()).unwrap_or_default()
}

/// The floor of a verifier, as the count of its replies and the count of them that fail at least 1 check. A tier must
/// catch more replies than the tier below. More checks alone add no reply, so they can not raise it.
pub fn floor_caught(verifier: &Json) -> (u64, u64) {
    let floor = verifier.get("floor").map(|f| f.as_arr().to_vec()).unwrap_or_default();
    let caught = floor.iter().filter(|r| r.get("failed").is_some_and(|x| !x.as_arr().is_empty())).count() as u64;
    (floor.len() as u64, caught)
}

/// The traps a verifier proves its wrong reply fails, by their number.
fn caught(verifier: &Json) -> BTreeSet<String> {
    verifier.get("traps").map(|t| t.as_arr().iter().filter(|x| x.get("caught_by").is_some_and(|c| !c.as_arr().is_empty()))
        .filter_map(|x| x.get("n").map(|n| match n { Json::Num(s) => s.clone(), Json::Str(s) => s.clone(), _ => String::new() }))
        .collect()).unwrap_or_default()
}

/// Prove that a tier is harder than the tier below. Each hit says why not. The tier below is proven already, as its
/// task is Accepted.
pub fn prove(tier: u32, lines: &TierLines, lower_seed: &Json, lower_verifier: &Json, upper_seed: &Json,
             upper_verifier: &Json) -> Vec<String> {
    let mut hits = Vec::new();
    if tier < 2 || tier > MAX_TIERS {
        hits.push(format!("A tier runs from 2 to {}, and this is tier {}", MAX_TIERS, tier));
    }
    let moves: Vec<Option<Move>> = lines.moves.iter().map(|m| Move::parse(m)).collect();
    if lines.moves.is_empty() {
        hits.push("The tier names no move on its line Moves".to_string());
    }
    for (name, m) in lines.moves.iter().zip(&moves) {
        if m.is_none() {
            hits.push(format!("{} is not a move. The moves are {}", name,
                              Move::ALL.iter().map(|m| m.name()).collect::<Vec<_>>().join(", ")));
        }
    }
    let lower: BTreeSet<(String, String, String)> = trap_keys(lower_seed).into_iter().map(|(k, s, w, _)| (k, s, w)).collect();
    let upper = trap_keys(upper_seed);
    let proven = caught(upper_verifier);
    let new: Vec<(usize, &(String, String, String, String))> = upper.iter().enumerate()
        .filter(|(_, (k, s, w, _))| !lower.contains(&(k.clone(), s.clone(), w.clone())))
        .collect();
    let new_proven: Vec<&(usize, &(String, String, String, String))> = new.iter().filter(|(i, _)| proven.contains(&(i + 1).to_string())).collect();
    if new_proven.is_empty() {
        hits.push("The tier adds no new trap whose wrong reply fails a check it owns. A new trap has a kind, a step, or a wrong input that no trap of the tier below has".to_string());
    }
    for m in moves.iter().flatten() {
        if m.adds_trap() && !new_proven.iter().any(|(_, t)| t.3.contains(&format!("Move {}", m.name()))) {
            hits.push(format!("The move {} adds a trap, so a new trap of the tier names Move {} in its words, and its wrong reply fails", m.name(), m.name()));
        }
    }
    // A tier changes what the solver sees. A tier whose surface is the surface of the tier below, byte for byte, is a
    // copy of that task, whatever its seed file says. Design issue 93.
    let desk = |v: &Json| v.get("surface_sha256").and_then(Json::as_str).map(str::to_string);
    if let (Some(l), Some(u)) = (desk(lower_verifier), desk(upper_verifier)) {
        if !l.is_empty() && l == u {
            hits.push("The tier shows the solver the same desk as the tier below, byte for byte. A tier changes what the solver sees, like a new file, a changed overlay, or a new request".to_string());
        }
    }
    let (ln, lc) = floor_caught(lower_verifier);
    let (un, uc) = floor_caught(upper_verifier);
    if uc != un {
        hits.push(format!("{} of the {} floor replies of the tier pass. Every one must fail", un - uc, un));
    }
    if uc <= lc {
        hits.push(format!("The floor of the tier catches {} replies, not more than the {} of the tier below", uc, lc.min(ln)));
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    #[test]
    fn moves_parse_and_name_each_other() {
        for m in Move::ALL {
            assert_eq!(Move::parse(m.name()), Some(m));
            assert!(!m.what().is_empty());
        }
        assert_eq!(Move::parse("Shuffle"), None);
        assert!(Move::StaleCopy.adds_trap() && !Move::HideMethod.adds_trap());
    }

    #[test]
    fn tier_lines_and_numbers() {
        let l = tier_lines("## Title\nTier of. CHM004\nMoves. HideMethod, StaleCopy.\n");
        assert_eq!(l.tier_of.as_deref(), Some("CHM004"));
        assert_eq!(l.moves, vec!["HideMethod", "StaleCopy"]);
        assert_eq!(tier_number(Path::new("seeds/S06/tiers/CHM004_T3.md")), Some(3));
        assert_eq!(tier_number(Path::new("seeds/S06/CHM004.md")), Some(1));
        assert_eq!(tier_number(Path::new("seeds/S06/tiers/CHM004_T1.md")), None);
    }

    fn v(failed: &[usize], checks: usize, caught: &[u32]) -> Json {
        let floor: Vec<String> = failed.iter().map(|n| format!("{{\"failed\": [{}], \"reply\": \"r\"}}",
            (1..=*n).map(|i| i.to_string()).collect::<Vec<_>>().join(", "))).collect();
        let traps: Vec<String> = caught.iter().map(|n| format!("{{\"n\": {}, \"caught_by\": [1]}}", n)).collect();
        parse(&format!("{{\"checks\": [{}], \"floor\": [{}], \"traps\": [{}]}}",
                       (0..checks).map(|_| "\"c\"").collect::<Vec<_>>().join(", "), floor.join(", "), traps.join(", "))).unwrap()
    }

    fn with_desk(v: Json, sha: &str) -> Json {
        match v {
            Json::Obj(mut m) => {
                m.push(("surface_sha256".into(), Json::Str(sha.into())));
                Json::Obj(m)
            }
            j => j,
        }
    }

    #[test]
    fn a_tier_with_the_same_desk_is_refused() {
        let lines = tier_lines("Moves. StaleCopy\n");
        let lower = seed(&[("number", "S4", "a", "Revised")]);
        let upper = seed(&[("number", "S4", "a", "Revised"), ("number", "S5", "b", "A draft count. Move StaleCopy.")]);
        let lv = with_desk(v(&[5, 2], 5, &[1]), "aa11");
        let hits = prove(2, &lines, &lower, &lv, &upper, &with_desk(v(&[5, 3, 3], 5, &[1, 2]), "aa11"));
        assert_eq!(hits.len(), 1, "{:?}", hits);
        assert!(hits[0].contains("the same desk as the tier below, byte for byte"), "{:?}", hits);
        // A changed desk passes.
        let hits = prove(2, &lines, &lower, &lv, &upper, &with_desk(v(&[5, 3, 3], 5, &[1, 2]), "bb22"));
        assert!(hits.is_empty(), "{:?}", hits);
    }

    fn seed(traps: &[(&str, &str, &str, &str)]) -> Json {
        let t: Vec<String> = traps.iter().map(|(k, s, w, f)| format!(
            "{{\"kind\": \"{}\", \"step_or_check\": \"{}\", \"wrong_input\": \"{}\", \"fact\": \"{}\"}}", k, s, w, f)).collect();
        parse(&format!("{{\"traps\": [{}]}}", t.join(", "))).unwrap()
    }

    #[test]
    fn a_new_proven_trap_and_a_rising_share_pass() {
        let lines = tier_lines("Moves. StaleCopy\n");
        let lower = seed(&[("number", "S4", "a", "Revised")]);
        let upper = seed(&[("number", "S4", "a", "Revised"), ("number", "S5", "b", "A draft count. Move StaleCopy.")]);
        let hits = prove(2, &lines, &lower, &v(&[5, 2], 5, &[1]), &upper, &v(&[5, 3, 3], 5, &[1, 2]));
        assert!(hits.is_empty(), "{:?}", hits);
    }

    #[test]
    fn more_checks_alone_are_refused() {
        // The tier below fails 7 of 10. The tier adds checks, so it fails 9, but adds no trap.
        let lines = tier_lines("Moves. HideMethod\n");
        let s = seed(&[("number", "S4", "a", "Revised")]);
        let hits = prove(2, &lines, &s, &v(&[5, 2], 5, &[1]), &s, &v(&[6, 3], 7, &[1]));
        assert!(hits.iter().any(|h| h.contains("adds no new trap")), "{:?}", hits);
    }

    #[test]
    fn a_floor_that_does_not_grow_is_refused() {
        let lines = tier_lines("Moves. ExtraSource\n");
        let lower = seed(&[("number", "S4", "a", "Revised")]);
        let upper = seed(&[("number", "S4", "a", "Revised"), ("number", "S5", "b", "Move ExtraSource")]);
        // The same 2 replies, each failing more checks, is not a larger floor.
        let hits = prove(2, &lines, &lower, &v(&[5, 2], 5, &[1]), &upper, &v(&[5, 5], 5, &[1, 2]));
        assert!(hits.iter().any(|h| h.contains("catches 2 replies, not more than the 2")), "{:?}", hits);
        // A reply of the floor that passes is refused.
        let hits = prove(2, &lines, &lower, &v(&[5, 2], 5, &[1]), &upper, &v(&[5, 2, 0], 5, &[1, 2]));
        assert!(hits.iter().any(|h| h.contains("Every one must fail")), "{:?}", hits);
    }

    #[test]
    fn a_move_that_adds_a_trap_needs_its_trap() {
        let lines = tier_lines("Moves. StaleCopy\n");
        let lower = seed(&[("number", "S4", "a", "Revised")]);
        let upper = seed(&[("number", "S4", "a", "Revised"), ("number", "S5", "b", "Another fact")]);
        let hits = prove(2, &lines, &lower, &v(&[5, 2], 5, &[1]), &upper, &v(&[5, 3, 3], 5, &[1, 2]));
        assert!(hits.iter().any(|h| h.contains("names Move StaleCopy")), "{:?}", hits);
        let hits = prove(2, &tier_lines("Moves. Shuffle\n"), &lower, &v(&[5, 2], 5, &[1]), &upper, &v(&[5, 3, 3], 5, &[1, 2]));
        assert!(hits.iter().any(|h| h.contains("is not a move")), "{:?}", hits);
        let hits = prove(6, &lines, &lower, &v(&[5, 2], 5, &[1]), &upper, &v(&[5, 3, 3], 5, &[1, 2]));
        assert!(hits.iter().any(|h| h.contains("from 2 to 5")), "{:?}", hits);
    }
}
