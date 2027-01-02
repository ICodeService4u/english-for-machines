//! Enforces that `Cargo.lock` holds only crates listed in `DEPENDENCIES.md` (currently zero),
//! with no build script and no git/path dependencies.

use std::collections::BTreeSet;
use std::path::Path;

const CRATES_IO: &str = "registry+https://github.com/rust-lang/crates.io-index";

fn crate_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn allowed() -> BTreeSet<String> {
    let text = std::fs::read_to_string(crate_dir().join("DEPENDENCIES.md")).expect("DEPENDENCIES.md");
    let mut out = BTreeSet::new();
    let mut in_table = false;
    for line in text.lines() {
        if line.starts_with("| Crate |") {
            in_table = true;
            continue;
        }
        if !in_table {
            continue;
        }
        if !line.starts_with('|') {
            break;
        }
        let first = line.trim_matches('|').split('|').next().unwrap_or("").trim();
        if !first.is_empty() && !first.starts_with("---") {
            out.insert(first.to_string());
        }
    }
    out
}

fn packages() -> Vec<(String, Option<String>, Option<String>)> {
    let text = std::fs::read_to_string(crate_dir().join("Cargo.lock")).expect("Cargo.lock is committed");
    let mut out = Vec::new();
    for block in text.split("[[package]]").skip(1) {
        let mut name = None;
        let mut source = None;
        let mut checksum = None;
        for line in block.lines() {
            let line = line.trim();
            let value = |key: &str| {
                line.strip_prefix(key)
                    .map(|v| v.trim_start().trim_start_matches('=').trim().trim_matches('"').to_string())
            };
            if line.starts_with("name ") || line.starts_with("name=") {
                name = value("name");
            } else if line.starts_with("source") {
                source = value("source");
            } else if line.starts_with("checksum") {
                checksum = value("checksum");
            }
        }
        out.push((name.expect("each package has a name"), source, checksum));
    }
    out
}

#[test]
fn each_crate_is_allowed_and_pinned() {
    let allowed = allowed();
    let mut bad = Vec::new();
    for (name, source, checksum) in packages() {
        if name == env!("CARGO_PKG_NAME") && source.is_none() {
            continue;
        }
        if !allowed.contains(&name) {
            bad.push(format!("{} is not a row of DEPENDENCIES.md", name));
        }
        if source.as_deref() != Some(CRATES_IO) {
            bad.push(format!("{} does not come from crates.io", name));
        }
        if checksum.map_or(true, |c| c.len() != 64) {
            bad.push(format!("{} has no checksum", name));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join(". "));
}

#[test]
fn the_crate_has_no_build_script() {
    assert!(!crate_dir().join("build.rs").exists(), "efmc_core holds no build.rs");
}

#[test]
fn each_dependency_comes_by_version() {
    let text = std::fs::read_to_string(crate_dir().join("Cargo.toml")).expect("Cargo.toml");
    for word in ["git =", "git=", "path =", "path="] {
        for line in text.lines().filter(|l| l.contains(word)) {
            assert!(
                line.trim_start().starts_with("path = \"src/"),
                "Cargo.toml names a dependency by {}: {}",
                word,
                line
            );
        }
    }
}
