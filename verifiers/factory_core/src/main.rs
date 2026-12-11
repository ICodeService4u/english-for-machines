//! The program factory_core. ops/aqc_patch2.md, part 3, lists its commands. Each reads files and writes files. Hits go
//! to standard error. The exit code is 0 when the command passed, 1 when a gate, a rule, or a grade failed, and 2 when
//! the input could not be read.

use std::path::Path;
use std::process::ExitCode;

use factory_core::json::{canonical, parse, Json};
use factory_core::{accept, attest, build, gate, review, seed, tier, vary, EXIT_FAIL, EXIT_PASS, EXIT_UNREADABLE};

const USAGE: &str = "Usage  factory_core version
       factory_core seed SNAPSHOT SEED OUT
       factory_core build SNAPSHOT SEED_JSON OUT
       factory_core gate BUNDLE OUT
       factory_core review BUNDLE OUT
       factory_core accept BUNDLE HARDENED REVIEWS OUT
       factory_core pipeline BUNDLE GATE_OUT TASK_OUT
       factory_core grade TASK WORK [STATE]
       factory_core app call TASK STATE APP.TOOL ARGS_JSON
       factory_core vary SNAPSHOT SEED_JSON RUN_SEED OUT [COUNT]
       factory_core attest ROOT SNAPSHOT_ID AQC_ATTESTATION [SCRIPTS]
       factory_core overlay SNAPSHOT TIER_SEED OUT
       factory_core tier TIER_SEED LOWER_SEED_JSON LOWER_VERIFIER UPPER_SEED_JSON UPPER_VERIFIER";

fn code(n: i32) -> ExitCode {
    ExitCode::from(n as u8)
}

fn unreadable(msg: &str) -> ExitCode {
    eprintln!("{}", msg);
    code(EXIT_UNREADABLE)
}

fn hits(list: &[String]) -> ExitCode {
    for h in list {
        eprintln!("{}", h);
    }
    code(EXIT_FAIL)
}

fn read_json(p: &str) -> Result<Json, String> {
    let text = std::fs::read_to_string(p).map_err(|e| format!("{} can not be read, {}", p, e))?;
    parse(&text).map_err(|e| format!("{} is not JSON, {}", p, e))
}

fn write(out: &str, name: &str, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    std::fs::write(Path::new(out).join(name), text).map_err(|e| e.to_string())
}

fn cmd_seed(snapshot: &str, seed_file: &str, out: &str) -> ExitCode {
    let Ok(text) = std::fs::read_to_string(seed_file) else { return unreadable(&format!("{} can not be read", seed_file)) };
    let name = Path::new(seed_file).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let parent = Path::new(seed_file).parent();
    let sid = parent.and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // A tier sits in seeds/SNN/tiers.
    let rel = if sid == "tiers" {
        let snap = parent.and_then(Path::parent).and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        format!("seeds/{}/tiers/{}", snap, name)
    } else {
        format!("seeds/{}/{}", sid, name)
    };
    let s = match seed::Seed::parse(&rel, &text) {
        Ok(s) => s,
        Err(e) => return hits(&[format!("seed. {}. {}", seed_file, e)]),
    };
    let files = seed::snapshot_reader(Path::new(snapshot));
    match seed::work(&s, &files) {
        Ok(w) => match write(out, "seed.json", &canonical(&seed::seed_json(&s, &w))) {
            Ok(()) => code(EXIT_PASS),
            Err(e) => unreadable(&e),
        },
        Err(e) => hits(&[format!("seed. {}. {}", seed_file, e)]),
    }
}

fn cmd_build(snapshot: &str, seed_json: &str, out: &str) -> ExitCode {
    let j = match read_json(seed_json) {
        Ok(j) => j,
        Err(e) => return unreadable(&e),
    };
    let s = match seed::Seed::from_json(&j) {
        Ok(s) => s,
        Err(e) => return unreadable(&e),
    };
    let files = seed::snapshot_reader(Path::new(snapshot));
    let w = match seed::work(&s, &files) {
        Ok(w) => w,
        Err(e) => return hits(&[format!("build. {}. {}", s.id, e)]),
    };
    match build::build(Path::new(snapshot), &s, &w, Path::new(out)) {
        Ok(()) => code(EXIT_PASS),
        Err(e) => hits(&[format!("build. {}. {}", s.id, e)]),
    }
}

fn cmd_gate(bundle: &str, out: &str) -> ExitCode {
    match gate::gate(Path::new(bundle)) {
        Ok(h) => match write(out, "hardened.json", &canonical(h.record())) {
            Ok(()) => code(EXIT_PASS),
            Err(e) => unreadable(&e),
        },
        Err(list) => hits(&list.iter().map(|h| format!("gate. {}. {}", bundle, h)).collect::<Vec<_>>()),
    }
}

fn cmd_review(bundle: &str, out: &str) -> ExitCode {
    match review::stub_review(Path::new(bundle)) {
        Ok(j) => match write(out, review::REVIEWS, &canonical(&j)) {
            Ok(()) => code(EXIT_PASS),
            Err(e) => unreadable(&e),
        },
        Err(e) => unreadable(&e),
    }
}

fn cmd_accept(bundle: &str, hardened: &str, reviews: &str, out: &str) -> ExitCode {
    let r = match read_json(reviews) {
        Ok(j) => j,
        Err(e) => return unreadable(&e),
    };
    let h = match gate::Hardened::load(Path::new(bundle), Path::new(hardened)) {
        Ok(h) => h,
        Err(list) => return hits(&list.iter().map(|h| format!("accept. {}. {}", bundle, h)).collect::<Vec<_>>()),
    };
    match accept::accept(h, &r, Path::new(out)) {
        Ok(_) => code(EXIT_PASS),
        Err(list) => hits(&list.iter().map(|h| format!("accept. {}. {}", bundle, h)).collect::<Vec<_>>()),
    }
}

/// Run gate once, stub review, write hardened.json and reviews.json to gate_out, and pass the live Hardened value to
/// accept directly so gate(bundle) is never evaluated twice.
fn cmd_pipeline(bundle: &str, gate_out: &str, task_out: &str) -> ExitCode {
    let b = Path::new(bundle);
    let h = match gate::gate(b) {
        Ok(h) => h,
        Err(list) => return hits(&list.iter().map(|h| format!("gate. {}. {}", bundle, h)).collect::<Vec<_>>()),
    };
    if let Err(e) = write(gate_out, "hardened.json", &canonical(h.record())) {
        return unreadable(&e);
    }
    let r = match review::stub_review(b) {
        Ok(r) => r,
        Err(e) => return unreadable(&e),
    };
    if let Err(e) = write(gate_out, review::REVIEWS, &canonical(&r)) {
        return unreadable(&e);
    }
    match accept::accept(h, &r, Path::new(task_out)) {
        Ok(_) => code(EXIT_PASS),
        Err(list) => hits(&list.iter().map(|h| format!("accept. {}. {}", bundle, h)).collect::<Vec<_>>()),
    }
}

fn cmd_app_call(task: &str, state: &str, tool: &str, args: &str) -> ExitCode {
    match factory_core::apps::cli_call(Path::new(task), Path::new(state), tool, args) {
        Ok(Ok(j)) => {
            println!("{}", canonical(&j).trim_end());
            code(EXIT_PASS)
        }
        Ok(Err(why)) => {
            println!("{}", canonical(&Json::Obj(vec![("error".into(), Json::Str(why))])).trim_end());
            code(EXIT_FAIL)
        }
        Err(e) => unreadable(&e),
    }
}

fn cmd_grade_apps(task: &str, work: &str, state: &str) -> ExitCode {
    let a = match accept::Accepted::load(Path::new(task)) {
        Ok(a) => a,
        Err(list) => {
            for h in &list {
                eprintln!("grade. {}. {}", task, h);
            }
            return code(EXIT_UNREADABLE);
        }
    };
    let v = accept::grade_apps(&a, Path::new(task), Path::new(work), Path::new(state));
    println!("{}", canonical(&v.to_json()).trim_end());
    code(if v.pass() { EXIT_PASS } else { EXIT_FAIL })
}

fn cmd_grade(task: &str, work: &str) -> ExitCode {
    let a = match accept::Accepted::load(Path::new(task)) {
        Ok(a) => a,
        Err(list) => {
            for h in &list {
                eprintln!("grade. {}. {}", task, h);
            }
            return code(EXIT_UNREADABLE);
        }
    };
    let v = accept::grade(&a, Path::new(work));
    println!("{}", canonical(&v.to_json()).trim_end());
    code(if v.pass() { EXIT_PASS } else { EXIT_FAIL })
}

fn cmd_vary(snapshot: &str, seed_json: &str, run_seed: &str, out: &str, count: &str) -> ExitCode {
    let Ok(count) = count.parse::<usize>() else { return unreadable("COUNT is a whole number") };
    let j = match read_json(seed_json) {
        Ok(j) => j,
        Err(e) => return unreadable(&e),
    };
    let s = match seed::Seed::from_json(&j) {
        Ok(s) => s,
        Err(e) => return unreadable(&e),
    };
    let _ = std::fs::remove_dir_all(out);
    if let Err(e) = std::fs::create_dir_all(out) {
        return unreadable(&e.to_string());
    }
    match vary::vary(Path::new(snapshot), &s, run_seed, count, Path::new(out)) {
        Ok(record) => match write(out, "variations.json", &canonical(&record)) {
            Ok(()) => code(EXIT_PASS),
            Err(e) => unreadable(&e),
        },
        Err(e) => hits(&[format!("vary. {}. {}", s.id, e)]),
    }
}

fn cmd_attest(root: &str, sid: &str, aqc: &str, scripts: Option<&str>) -> ExitCode {
    let j = match read_json(aqc) {
        Ok(j) => j,
        Err(e) => return unreadable(&e),
    };
    let scripts = scripts.map(Path::new).map(Path::to_path_buf).unwrap_or_else(|| Path::new(root).join("scripts"));
    match attest::attest(Path::new(root), &scripts, sid, &j) {
        Ok(text) => {
            print!("{}", text);
            code(EXIT_PASS)
        }
        Err(e) => hits(&[format!("attest. {}. {}", sid, e)]),
    }
}

/// The world of a tier, its snapshot with its overlay, written to OUT as a snapshot folder. ops/hardening_spec.md.
fn cmd_overlay(snapshot: &str, seed_file: &str, out: &str) -> ExitCode {
    let Ok(text) = std::fs::read_to_string(seed_file) else { return unreadable(&format!("{} can not be read", seed_file)) };
    let request = factory_core::re::Regex::new(r"^Arrives as\. (world/\S+?)\.?\s*$").ok().and_then(|r| {
        text.lines().find_map(|l| {
            let chars: Vec<char> = l.chars().collect();
            r.match_whole(&chars).and_then(|m| m.group(1))
        })
    });
    match tier::overlay(Path::new(snapshot), Path::new(seed_file), request.as_deref(), Path::new(out)) {
        Ok(added) => {
            for a in added {
                println!("{}", a);
            }
            code(EXIT_PASS)
        }
        Err(list) => hits(&list.iter().map(|h| format!("overlay. {}. {}.", seed_file, h)).collect::<Vec<_>>()),
    }
}

/// Prove a tier harder than the tier below. ops/hardening_spec.md, the part Proof that a tier is harder.
fn cmd_tier(seed_file: &str, lower_seed: &str, lower_verifier: &str, upper_seed: &str, upper_verifier: &str) -> ExitCode {
    let Ok(text) = std::fs::read_to_string(seed_file) else { return unreadable(&format!("{} can not be read", seed_file)) };
    let Some(n) = tier::tier_number(Path::new(seed_file)) else { return hits(&[format!("tier. {}. The name of a tier file ends in _T and a number from 2.", seed_file)]) };
    let mut read = Vec::new();
    for p in [lower_seed, lower_verifier, upper_seed, upper_verifier] {
        match read_json(p) {
            Ok(j) => read.push(j),
            Err(e) => return unreadable(&e),
        }
    }
    let lines = tier::tier_lines(&text);
    let list = tier::prove(n, &lines, &read[0], &read[1], &read[2], &read[3]);
    if list.is_empty() {
        let (_, caught) = tier::floor_caught(&read[3]);
        let (_, below) = tier::floor_caught(&read[1]);
        println!("Tier {} is harder. Its floor catches {} replies, and the tier below {}.", n, caught, below);
        code(EXIT_PASS)
    } else {
        hits(&list.iter().map(|h| format!("tier. {}. {}.", seed_file, h)).collect::<Vec<_>>())
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        ["version"] => {
            println!("factory_core {} contract {}", env!("CARGO_PKG_VERSION"), factory_core::CONTRACT_VERSION);
            code(EXIT_PASS)
        }
        ["seed", snapshot, seed_file, out] => cmd_seed(snapshot, seed_file, out),
        ["build", snapshot, seed_json, out] => cmd_build(snapshot, seed_json, out),
        ["gate", bundle, out] => cmd_gate(bundle, out),
        ["review", bundle, out] => cmd_review(bundle, out),
        ["accept", bundle, hardened, reviews, out] => cmd_accept(bundle, hardened, reviews, out),
        ["pipeline", bundle, gate_out, task_out] => cmd_pipeline(bundle, gate_out, task_out),
        ["grade", task, work] => cmd_grade(task, work),
        ["grade", task, work, state] => cmd_grade_apps(task, work, state),
        ["app", "call", task, state, tool, args] => cmd_app_call(task, state, tool, args),
        ["vary", snapshot, seed_json, run_seed, out] => cmd_vary(snapshot, seed_json, run_seed, out, "1"),
        ["vary", snapshot, seed_json, run_seed, out, count] => cmd_vary(snapshot, seed_json, run_seed, out, count),
        ["attest", root, sid, aqc] => cmd_attest(root, sid, aqc, None),
        ["attest", root, sid, aqc, scripts] => cmd_attest(root, sid, aqc, Some(scripts)),
        ["overlay", snapshot, seed_file, out] => cmd_overlay(snapshot, seed_file, out),
        ["tier", seed_file, ls, lv, us, uv] => cmd_tier(seed_file, ls, lv, us, uv),
        _ => unreadable(USAGE),
    }
}
