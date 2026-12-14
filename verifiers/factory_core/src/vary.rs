//! Variations. ops/aqc_patch2.md, part 11, and ops/aqc_plan.md, the part Variations.
//!
//! A variation draws new values for the number items of What can change, with the stream of the contract, seeded from
//! the run seed and the seed ID. In this first version an item changes only the cell that its step reads. The seed is
//! worked out again on the changed snapshot, with new values for its steps, its checks, and the wrong answer of each
//! trap. Then the value scan runs on every world file. A draw that leaves an old value is dropped, and a new one is
//! drawn, up to MAX_DRAWS. Every gate and the floor then run on the variation, as on any seed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::dec::Dec;
use crate::draw::{mentions_old, stream_key, Stream};
use crate::grammar::{parse_value, Check, Value};
use crate::json::Json;
use crate::review::read_parts;
use crate::seed::{check_numbers, seed_json, snapshot_reader, work, Seed, Worked};
use crate::surface::{copy_dir, csv_text, manifest_paths};
use crate::working::{csv_rows, evaluate, matches};

/// The most draws for 1 variation.
pub const MAX_DRAWS: usize = 20;

/// A cell a number item changes.
#[derive(Clone, Debug)]
struct Item {
    step: String,
    path: String,
    key: String,
    column: String,
    old: String,
    from: String,
    to: String,
    by: String,
}

fn s(v: &str) -> Json {
    Json::Str(v.to_string())
}

/// The number items of What can change whose item is a read of the Working table. The notes say why any other is
/// left as it is.
fn items(seed: &Seed, files: &dyn Fn(&str) -> Option<String>) -> (Vec<Item>, Vec<String>) {
    let (mut out, mut notes) = (Vec::new(), Vec::new());
    let rows: Vec<&Vec<String>> = seed.change_rows.iter().filter(|r| r.first().is_some_and(|c| c != "Item")).collect();
    for r in rows {
        let cell = |i: usize| r.get(i).cloned().unwrap_or_default();
        if cell(1) != "number" {
            notes.push(format!("The item {} is of the kind {}, which this version does not vary.", cell(0), cell(1)));
            continue;
        }
        let Some(step) = seed.steps.iter().find(|st| st.name == cell(0) && st.op == "read") else {
            notes.push(format!("The item {} is not a read of the Working table, so this version does not vary it.", cell(0)));
            continue;
        };
        let Some((path, key, column)) = read_parts(&step.inputs) else {
            notes.push(format!("The read of {} can not be parsed.", cell(0)));
            continue;
        };
        let text = files(&path).unwrap_or_default();
        let rows = csv_rows(&text);
        let col = rows.first().and_then(|h| h.iter().position(|x| *x == column));
        let old = col.and_then(|c| rows[1..].iter().find(|row| row.first() == Some(&key)).and_then(|row| row.get(c).cloned()));
        match old {
            Some(old) if col.is_some_and(|c| is_total(&rows, c, &key, &old)) => notes.push(format!(
                "The cell of {} is the total of its column in {}, so this version does not vary it. A new total alone would disagree with the rows it adds up.",
                cell(0), path)),
            Some(old) => out.push(Item { step: step.name.clone(), path, key, column, old, from: cell(2), to: cell(3), by: cell(4) }),
            None => notes.push(format!("The cell of {} is not in {}.", cell(0), path)),
        }
    }
    (out, notes)
}

/// True when the cell of the row key in column col equals the sum of the numbers of the other rows of that column, with
/// at least 2 of them. Such a cell is a total. A trial found a variation that changed a
/// total and left its rows as they were.
fn is_total(rows: &[Vec<String>], col: usize, key: &str, old: &str) -> bool {
    let Some(old) = Dec::parse(old.trim()) else { return false };
    let others: Vec<Dec> = rows.iter().skip(1)
        .filter(|r| r.first().map(String::as_str) != Some(key))
        .filter_map(|r| r.get(col).and_then(|c| Dec::parse(c.trim())))
        .collect();
    others.len() >= 2 && others.iter().fold(Dec::zero(), |s, d| s.add(d)).eq_value(&old)
}

/// The text of a CSV file with 1 cell changed. Only the line of that row changes.
fn with_cell(text: &str, key: &str, column: &str, value: &str) -> Option<String> {
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    let header = csv_rows(lines.first()?).into_iter().next()?;
    let col = header.iter().position(|h| h == column)?;
    let i = (1..lines.len()).find(|&i| csv_rows(&lines[i]).first().and_then(|r| r.first()).map(String::as_str) == Some(key))?;
    let mut row = csv_rows(&lines[i]).into_iter().next()?;
    *row.get_mut(col)? = value.to_string();
    lines[i] = csv_text(&[row]).trim_end_matches('\n').to_string();
    Some(lines.join("\n"))
}

/// The text of a written number at the places of another.
fn like(v: &Dec, written: &str) -> String {
    v.round_half_up(Dec::places_of(written)).to_plain()
}

/// The seed again, with the new values of its steps, its checks, and the wrong answer of each trap.
fn rework(seed: &Seed, old: &Worked, files: &dyn Fn(&str) -> Option<String>, id: &str) -> Result<Seed, String> {
    let new = evaluate(&seed.steps, files, &BTreeMap::new())?;
    let mut out = seed.clone();
    out.id = id.to_string();
    for st in &mut out.steps {
        st.value = like(&new[&st.name], &st.value);
    }
    let swap = |n: &str| -> String {
        let mut got = n.to_string();
        for st in &seed.steps {
            if matches(&old.values[&st.name], n) {
                got = like(&new[&st.name], n);
            }
        }
        got
    };
    let mut lines = Vec::new();
    for c in &seed.checks {
        let mut text = c.text.clone();
        if let (Some(v), Some(Value::Number(_))) = (c.groups.get("value"), c.groups.get("value").and_then(|v| parse_value(v))) {
            if let Some(head) = text.strip_suffix(&format!("{}.", v)) {
                text = format!("{}{}.", head, swap(v));
            }
        }
        lines.push(format!("{}. {}", c.number.unwrap_or(0), text));
    }
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let (checks, problems): (Vec<Check>, _) = crate::grammar::parse_checks(&refs);
    out.checks = checks;
    out.check_problems = problems;
    let numbers: BTreeSet<String> = seed.checks.iter().flat_map(check_numbers).collect();
    out.right = seed.right.iter().map(|line| {
        line.split(' ').map(|w| {
            let bare = w.trim_end_matches('.');
            if numbers.contains(bare) { w.replacen(bare, &swap(bare), 1) } else { w.to_string() }
        }).collect::<Vec<_>>().join(" ")
    }).collect();
    let last = &seed.steps.last().ok_or("the seed lacks a Working table")?.name;
    for t in out.traps.iter_mut().filter(|t| t.kind == "number") {
        let over = BTreeMap::from([(t.step_or_check.clone(), t.wrong_input.clone())]);
        if let Ok(wrong) = evaluate(&seed.steps, files, &over) {
            t.wrong_answer = like(&wrong[last], &t.wrong_answer);
        }
    }
    Ok(out)
}

/// Write each variation that passed under out, as vNN/snapshot and vNN/seed.json, and variations.json. count is how
/// many variations to make. Err when the input can not be read.
pub fn vary(snapshot: &Path, seed: &Seed, run_seed: &str, count: usize, out: &Path) -> Result<Json, String> {
    let files = snapshot_reader(snapshot);
    let old = work(seed, &files)?;
    let (items, mut notes) = items(seed, &files);
    let mut stream = Stream::new(stream_key(run_seed, &seed.id));
    let mut made = Vec::new();
    let world = manifest_paths(snapshot);
    if items.is_empty() {
        notes.push("The seed lacks a number item that this version can vary, so it does not get a variation.".to_string());
    }
    'each: for n in 1..=count {
        if items.is_empty() {
            break;
        }
        let id = format!("v{:02}_{}", n, seed.id);
        let dir = out.join(format!("v{:02}", n));
        let mut dropped = Vec::new();
        for attempt in 1..=MAX_DRAWS {
            let mut draws = Vec::new();
            for it in &items {
                let Some(v) = stream.draw_number(&it.from, &it.to, &it.by) else {
                    notes.push(format!("The range of the item {} can not be drawn from.", it.step));
                    break 'each;
                };
                draws.push((it, like(&v, &it.old)));
            }
            let snap = dir.join("snapshot");
            let _ = std::fs::remove_dir_all(&dir);
            copy_dir(snapshot, &snap).map_err(|e| e.to_string())?;
            for (it, new) in &draws {
                let p = snap.join(&it.path);
                let text = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
                let changed = with_cell(&text, &it.key, &it.column, new).ok_or_else(|| format!("the cell of {} can not be changed", it.step))?;
                crate::surface::write_detached(&p, changed.as_bytes()).map_err(|e| e.to_string())?;
            }
            // The old values. Each drawn cell, and the written value of each step whose value changed.
            let new_files = snapshot_reader(&snap);
            let mut left = draws.iter().find(|(it, new)| Dec::parse(new).zip(Dec::parse(&it.old)).is_some_and(|(a, b)| a.eq_value(&b)))
                .map(|(it, _)| format!("the draw keeps the old value of {}", it.step));
            let mut olds: BTreeSet<String> = draws.iter().map(|(it, _)| it.old.clone()).collect();
            if let Ok(now) = evaluate(&seed.steps, &new_files, &BTreeMap::new()) {
                olds.extend(seed.steps.iter().filter(|st| !matches(&now[&st.name], &st.value)).map(|st| st.value.clone()));
            }
            'scan: for rel in world.iter().filter(|_| left.is_none()) {
                let Some(text) = new_files(rel) else { continue };
                for o in &olds {
                    if mentions_old(&text, o) {
                        left = Some(format!("{} still states {}", rel, o));
                        break 'scan;
                    }
                }
            }
            if let Some(why) = left {
                dropped.push(Json::Obj(vec![("draw".into(), Json::Num(attempt.to_string())), ("why".into(), s(&why))]));
                continue;
            }
            let re = match rework(seed, &old, &new_files, &id) {
                Ok(r) => r,
                Err(e) => {
                    dropped.push(Json::Obj(vec![("draw".into(), Json::Num(attempt.to_string())), ("why".into(), s(&format!("the seed can not be worked out again, since {}", e)))]));
                    continue;
                }
            };
            let w = match work(&re, &new_files) {
                Ok(w) => w,
                Err(e) => {
                    dropped.push(Json::Obj(vec![("draw".into(), Json::Num(attempt.to_string())), ("why".into(), s(&format!("the seed can not be worked out again, since {}", e)))]));
                    continue;
                }
            };
            std::fs::write(dir.join("seed.json"), crate::json::canonical(&seed_json(&re, &w))).map_err(|e| e.to_string())?;
            made.push(Json::Obj(vec![
                ("id".into(), s(&id)),
                ("folder".into(), s(&format!("v{:02}", n))),
                ("draws".into(), Json::Arr(draws.iter().map(|(it, new)| Json::Obj(vec![
                    ("item".into(), s(&it.step)),
                    ("cell".into(), s(&format!("{} row {} column {}", it.path, it.key, it.column))),
                    ("old".into(), s(&it.old)),
                    ("new".into(), s(new)),
                ])).collect())),
                ("dropped".into(), Json::Arr(dropped)),
            ]));
            continue 'each;
        }
        let _ = std::fs::remove_dir_all(&dir);
        notes.push(format!("{} does not get a variation, since each of {} draws left an old value or failed. The values may all be stated in documents.", id, MAX_DRAWS));
        made.push(Json::Obj(vec![("id".into(), s(&id)), ("folder".into(), Json::Null), ("draws".into(), Json::Arr(Vec::new())), ("dropped".into(), Json::Arr(dropped))]));
    }
    Ok(Json::Obj(vec![
        ("seed".into(), s(&seed.id)),
        ("run_seed".into(), s(run_seed)),
        ("variations".into(), Json::Arr(made)),
        ("notes".into(), Json::Arr(notes.iter().map(|n| s(n)).collect())),
    ]))
}

/// The folder of a variation that passed, from variations.json.
pub fn folders(record: &Json) -> Vec<(String, PathBuf)> {
    record.get("variations").map(|v| v.as_arr().iter().filter_map(|x| {
        Some((x.get("id")?.as_str()?.to_string(), PathBuf::from(x.get("folder")?.as_str()?)))
    }).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(text: &str) -> Vec<Vec<String>> {
        csv_rows(text)
    }

    #[test]
    fn a_total_of_its_column_is_found() {
        let r = rows("kind,usd\nitem,10.50\nitem,4.50\nnote,\ntotal,15.00\n");
        assert!(is_total(&r, 1, "total", "15.00"));
        assert!(is_total(&r, 1, "total", "15"));
        // A cell that is not the sum of the others is a plain cell.
        let r = rows("kind,usd\nitem,10.50\nitem,4.50\ntotal,16.00\n");
        assert!(!is_total(&r, 1, "total", "16.00"));
        // 1 other row is not enough to call a cell a total.
        let r = rows("kind,usd\nitem,10.50\ntotal,10.50\n");
        assert!(!is_total(&r, 1, "total", "10.50"));
    }
}
