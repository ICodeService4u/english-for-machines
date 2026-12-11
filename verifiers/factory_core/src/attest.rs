//! The attestation of a snapshot. scripts/aqc/CONTRACT.md, the part The attestation, and scripts/aqc/attest.py.
//!
//! The core works out every hash of the attestation itself, the files of the manifest, the schema, and each seed with
//! its stamp. The result of each seed rule comes from the AQC, which runs in Python, so the core takes those results
//! from the attestation the AQC wrote and checks every other field against its own. The text it writes is the same,
//! byte for byte, as the text of python3 scripts/check_aqc.py attest.

use std::collections::BTreeMap;
use std::path::Path;

use crate::json::{canonical, Json};
use crate::re::Regex;
use crate::sha256;
use crate::surface::manifest_paths;

fn s(v: &str) -> Json {
    Json::Str(v.to_string())
}

fn first_number(text: &str, pattern: &str) -> Option<String> {
    let re = Regex::new(pattern).expect("a pattern");
    text.split('\n').find_map(|l| {
        let c: Vec<char> = l.chars().collect();
        re.match_whole(&c).and_then(|m| m.group(1))
    })
}

/// The seeds of a snapshot, as paths from the top of the repo, sorted.
fn seed_paths(root: &Path, sid: &str) -> Vec<String> {
    let re = Regex::new(r"^CHM[0-9]{3,}\.md$").expect("seed name");
    let dir = root.join("seeds").join(sid);
    let mut out: Vec<String> = std::fs::read_dir(&dir).map(|d| d.flatten().filter_map(|e| {
        let p = e.path();
        let name = e.file_name().to_string_lossy().into_owned();
        let c: Vec<char> = name.chars().collect();
        (p.is_file() && !p.is_symlink() && re.match_whole(&c).is_some()).then(|| format!("seeds/{}/{}", sid, name))
    }).collect()).unwrap_or_default();
    // The tiers of the seeds, in seeds/SNN/tiers, as the AQC lists them. ops/hardening_spec.md.
    let tier_re = Regex::new(r"^CHM[0-9]{3,}_T[2-5]\.md$").expect("tier name");
    let tiers = dir.join("tiers");
    if tiers.is_dir() && !tiers.is_symlink() {
        out.extend(std::fs::read_dir(&tiers).map(|d| d.flatten().filter_map(|e| {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            let c: Vec<char> = name.chars().collect();
            (p.is_file() && !p.is_symlink() && tier_re.match_whole(&c).is_some()).then(|| format!("seeds/{}/tiers/{}", sid, name))
        }).collect::<Vec<_>>()).unwrap_or_default());
    }
    out.sort();
    out
}

/// The attestation of snapshot sid, with the rule results of the AQC attestation aqc. scripts is the folder of the
/// AQC that wrote it, which holds its schema and its contract. Err when a hash of aqc differs
/// from the one the core works out.
pub fn attest(root: &Path, scripts: &Path, sid: &str, aqc: &Json) -> Result<String, String> {
    let folder = crate::seed::snapshot_folder(root, sid).ok_or_else(|| format!("snapshots lacks a folder for {}", sid))?;
    let schema_path = scripts.join("aqc/schema.toml");
    let schema = std::fs::read(&schema_path).map_err(|e| format!("the schema can not be read, {}", e))?;
    let version = first_number(&String::from_utf8_lossy(&schema), r"^version = ([0-9]+)\s*$").ok_or("the schema lacks a version")?;
    let contract = std::fs::read_to_string(scripts.join("aqc/CONTRACT.md")).map_err(|e| e.to_string())?;
    let contract_version = first_number(&contract, r"^Contract version ([0-9]+)\.$").ok_or("CONTRACT.md lacks a version")?;
    let mut files = Vec::new();
    for rel in manifest_paths(&folder) {
        let p = folder.join(&rel);
        if p.is_file() && !p.is_symlink() {
            files.push((rel.clone(), s(&sha256::hex(&std::fs::read(&p).map_err(|e| e.to_string())?))));
        }
    }
    let theirs: BTreeMap<String, &Json> = aqc.get("seeds").map(|a| a.as_arr().iter().filter_map(|x| x.get("path").and_then(Json::as_str).map(|p| (p.to_string(), x))).collect()).unwrap_or_default();
    let mut seeds = Vec::new();
    for rel in seed_paths(root, sid) {
        let bytes = std::fs::read(root.join(&rel)).map_err(|e| e.to_string())?;
        let stamp = first_number(&String::from_utf8_lossy(&bytes), r"^Schema\. ([0-9]+)\s*$").unwrap_or_else(|| "0".into());
        let rules = theirs.get(&rel).and_then(|x| x.get("rules")).cloned().ok_or_else(|| format!("the AQC attestation lacks {}", rel))?;
        seeds.push(Json::Obj(vec![
            ("path".into(), s(&rel)),
            ("sha256".into(), s(&sha256::hex(&bytes))),
            ("stamp".into(), Json::Num(stamp.parse::<u64>().unwrap_or(0).to_string())),
            ("rules".into(), rules),
        ]));
    }
    let ours = Json::Obj(vec![
        ("schema_version".into(), Json::Num(version)),
        ("schema_sha256".into(), s(&sha256::hex(&schema))),
        ("contract_version".into(), Json::Num(contract_version)),
        ("snapshot".into(), s(sid)),
        ("files".into(), Json::Obj(files)),
        ("seeds".into(), Json::Arr(seeds)),
    ]);
    let text = canonical(&ours);
    let theirs_text = canonical(aqc);
    if text != theirs_text {
        return Err("the AQC attestation differs from the one the core works out".into());
    }
    Ok(text)
}
