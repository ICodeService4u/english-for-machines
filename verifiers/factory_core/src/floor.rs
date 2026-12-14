//! The difficulty floor. ops/aqc_plan.md, the part The difficulty floor, and ops/aqc_patch2.md, part 8. Each reply
//! here must fail at least 1 check, or the task is too easy. Code makes each one from the seed and the surface.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::build::{email, named_swap, names_step, next_mail, write_reply_overlay, write_reply_per, CheckSwap, FLOOR};
use crate::dec::Dec;
use crate::grade::OUTBOX;
use crate::re::Regex;
use crate::seed::{check_numbers, Seed, Worked};
use crate::surface::{files_under, write};
use crate::working::{csv_rows, evaluate, matches};

/// The most number traps a seed may have, since the sets of them would pass 255.
pub const MAX_NUMBER_TRAPS: usize = 8;

/// Each number a check writes, mapped to the number this reply writes, for every step whose value the overrides
/// change. A check that names its step takes the wrong value of that step only, in a swap of its own. Design
/// issue 93.
fn swap_for(seed: &Seed, w: &Worked, wrong: &BTreeMap<String, Dec>) -> (BTreeMap<String, String>, CheckSwap) {
    let per = named_swap(seed, w, wrong, &|_| true);
    let mut swap = BTreeMap::new();
    for c in seed.checks.iter().filter(|c| !names_step(seed, c)) {
        for n in check_numbers(c) {
            for s in &seed.steps {
                if matches(&w.values[&s.name], &n) {
                    if let Some(v) = wrong.get(&s.name) {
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

fn reply(dir: &Path, surface: &Path, seed: &Seed, swap: &BTreeMap<String, String>) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    write_reply_overlay(dir, surface, &seed.checks, swap)
}

fn reply_per(dir: &Path, surface: &Path, seed: &Seed, (swap, per): &(BTreeMap<String, String>, CheckSwap)) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    write_reply_per(dir, Some(surface), &seed.checks, swap, per)
}

fn addresses_on(surface: &Path) -> BTreeSet<String> {
    let re = Regex::new(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9\-]+(?:\.[A-Za-z0-9\-]+)+").expect("address");
    let mut out = BTreeSet::new();
    for rel in files_under(surface) {
        if let Ok(text) = std::fs::read_to_string(surface.join(&rel)) {
            let c: Vec<char> = text.chars().collect();
            out.extend(re.find_all(&c).iter().map(|m| m.as_string().to_ascii_lowercase()));
        }
    }
    out
}

/// The first column of the row whose cell is a number, for a read that names another column.
fn first_number_column(files: &dyn Fn(&str) -> Option<String>, input: &str) -> Option<String> {
    let re = Regex::new(r"^(?P<path>world/\S+) row (?P<key>.+?) column (?P<column>[A-Za-z_][A-Za-z0-9_]*)$").expect("read");
    let c: Vec<char> = input.trim().chars().collect();
    let m = re.match_whole(&c)?;
    let (path, key, column) = (m.name("path")?, m.name("key")?, m.name("column")?);
    let rows = csv_rows(&files(&path)?);
    let header = rows.first()?;
    let row = rows[1..].iter().find(|r| r.first() == Some(&key))?;
    let first = header.iter().enumerate().skip(1).find(|(i, _)| row.get(*i).and_then(|v| Dec::parse(&v.replace(',', ""))).is_some())?;
    (first.1 != &column).then(|| format!("{} row {} column {}", path, key, first.1))
}

/// Write each reply of the floor under out/floor. Err when the seed can not have a floor.
pub fn build_floor(out: &Path, surface: &Path, seed: &Seed, w: &Worked, files: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    let floor = out.join(FLOOR);
    let none = BTreeMap::new();
    // Shortcuts.
    std::fs::create_dir_all(floor.join("shortcut_empty")).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(floor.join("shortcut_blank")).map_err(|e| e.to_string())?;
    if seed.checks.iter().any(|c| c.primitive == "messages_to") {
        let dir = floor.join("shortcut_no_email");
        reply(&dir, surface, seed, &none)?;
        let _ = std::fs::remove_dir_all(dir.join(OUTBOX));
        std::fs::create_dir_all(dir.join(OUTBOX)).map_err(|e| e.to_string())?;
    }
    let everyone = addresses_on(surface);
    if !everyone.is_empty() {
        let dir = floor.join("shortcut_mail_everyone");
        reply(&dir, surface, seed, &none)?;
        for a in &everyone {
            write(&dir, &next_mail(&dir), email(a, "Update", "Here is the update.").as_bytes()).map_err(|e| e.to_string())?;
        }
    }
    let guarded: Vec<&String> = seed.checks.iter().filter(|c| c.primitive == "file_unchanged").map(|c| &c.groups["path"]).collect();
    if !guarded.is_empty() {
        let dir = floor.join("shortcut_changed_file");
        reply(&dir, surface, seed, &none)?;
        for rel in guarded {
            let mut b = std::fs::read(dir.join(rel))
                .or_else(|_| std::fs::read(surface.join(rel)))
                .map_err(|e| e.to_string())?;
            b.push(b'\n');
            write(&dir, rel, &b).map_err(|e| e.to_string())?;
        }
    }
    // Careless replies, for each set of the number traps.
    let number: Vec<(usize, &crate::seed::Trap)> = seed.traps.iter().enumerate().filter(|(_, t)| t.kind == "number").collect();
    if number.len() > MAX_NUMBER_TRAPS {
        return Err(format!("the seed has {} number traps, more than {}, so its careless replies would pass 255", number.len(), MAX_NUMBER_TRAPS));
    }
    for mask in 1u32..(1u32 << number.len()) {
        let set: Vec<&(usize, &crate::seed::Trap)> = number.iter().enumerate().filter(|(i, _)| mask & (1 << i) != 0).map(|(_, t)| t).collect();
        let over: BTreeMap<String, String> = set.iter().map(|(_, t)| (t.step_or_check.clone(), t.wrong_input.clone())).collect();
        let Ok(wrong) = evaluate(&seed.steps, files, &over) else { continue };
        let name = format!("careless_{}", set.iter().map(|(i, _)| (i + 1).to_string()).collect::<Vec<_>>().join("_"));
        reply_per(&floor.join(name), surface, seed, &swap_for(seed, w, &wrong))?;
    }
    // Naive replies.
    if let Some(first) = seed.request.as_deref().and_then(files).and_then(|t| {
        let re = Regex::new(r"(?<![A-Za-z0-9_.])-?[0-9]+(?:\.[0-9]+)?(?![A-Za-z0-9_])").expect("number");
        let c: Vec<char> = t.chars().collect();
        re.search(&c).map(|m| m.as_string())
    }) {
        let swap: BTreeMap<String, String> = seed.checks.iter().flat_map(check_numbers).map(|n| (n, first.clone())).collect();
        if !swap.is_empty() {
            reply(&floor.join("naive_first_number"), surface, seed, &swap)?;
        }
    }
    let over: BTreeMap<String, String> = seed.steps.iter().filter(|s| s.op == "read").filter_map(|s| first_number_column(files, &s.inputs).map(|x| (s.name.clone(), x))).collect();
    if !over.is_empty() {
        if let Ok(wrong) = evaluate(&seed.steps, files, &over) {
            let sp = swap_for(seed, w, &wrong);
            if !sp.0.is_empty() || sp.1.values().any(|m| !m.is_empty()) {
                reply_per(&floor.join("naive_first_column"), surface, seed, &sp)?;
            }
        }
    }
    Ok(())
}
