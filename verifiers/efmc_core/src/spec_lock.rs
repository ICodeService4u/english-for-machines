use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecSignature {
    pub module_name: String,
    pub defs: Vec<(String, Vec<String>)>,
    pub witnesses: Vec<(String, String)>,
    pub obligations: Vec<(String, Vec<String>)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WitnessBoundSpec {
    pub name: String,
    pub min: Option<i128>,
    pub max: Option<i128>,
    pub eq: Option<i128>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TokKind {
    Ident,
    Int,
    Op,
    Punct,
}

#[derive(Debug, Clone)]
struct SpecToken {
    kind: TokKind,
    value: String,
}

fn is_top_keyword(tok: &SpecToken) -> bool {
    tok.kind == TokKind::Ident
        && matches!(
            tok.value.as_str(),
            "def" | "witness" | "theorem" | "conjecture"
        )
}

fn tokenize_spec(src: &str) -> Result<Vec<SpecToken>, String> {
    let bytes = src.as_bytes();
    let n = bytes.len();
    let mut i = 0usize;
    let mut out = Vec::new();

    while i < n {
        let b = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'#' || (b == b'-' && i + 1 < n && bytes[i + 1] == b'-') {
            while i < n && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if i + 1 < n {
            let two = &bytes[i..i + 2];
            if matches!(
                two,
                b":=" | b"==" | b"!=" | b"<=" | b">=" | b"->"
            ) {
                out.push(SpecToken {
                    kind: TokKind::Op,
                    value: String::from_utf8_lossy(two).to_string(),
                });
                i += 2;
                continue;
            }
        }
        if b.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < n && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                i += 1;
            }
            let val: String = src[start..i].chars().filter(|&c| c != '_').collect();
            out.push(SpecToken {
                kind: TokKind::Int,
                value: val,
            });
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            let start = i;
            i += 1;
            while i < n && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            out.push(SpecToken {
                kind: TokKind::Ident,
                value: src[start..i].to_string(),
            });
            continue;
        }
        if matches!(
            b,
            b'<' | b'>' | b'+' | b'-' | b'*' | b'/' | b'%' | b'^' | b':' | b',' | b';' | b'(' | b')' | b'[' | b']'
        ) {
            out.push(SpecToken {
                kind: TokKind::Punct,
                value: (b as char).to_string(),
            });
            i += 1;
            continue;
        }
        let ch = src[i..].chars().next().unwrap_or('?');
        return Err(format!("unexpected character `{}` at byte offset {}", ch, i));
    }

    Ok(out)
}

pub fn extract_signature(src: &str) -> Result<SpecSignature, String> {
    let toks = tokenize_spec(src)?;
    let n = toks.len();
    let mut i = 0usize;
    let mut module_name = String::new();

    if i < n && toks[i].value == "module" {
        i += 1;
        if i >= n || toks[i].kind != TokKind::Ident {
            return Err("expected module identifier after `module`".to_string());
        }
        module_name = toks[i].value.clone();
        i += 1;
        if i < n && toks[i].value == ";" {
            i += 1;
        }
    }

    let mut defs = Vec::new();
    let mut witnesses = Vec::new();
    let mut obligations = Vec::new();

    while i < n {
        if !is_top_keyword(&toks[i]) {
            return Err(format!(
                "expected top-level declaration (`def`, `witness`, `theorem`, `conjecture`), found `{}`",
                toks[i].value
            ));
        }
        let kw = toks[i].value.clone();
        if kw == "def" {
            let start = i;
            i += 1;
            if i >= n || toks[i].kind != TokKind::Ident {
                return Err("expected function name after `def`".to_string());
            }
            let dname = toks[i].value.clone();
            let mut depth = 0usize;
            i += 1;
            while i < n && !(depth == 0 && is_top_keyword(&toks[i])) {
                if matches!(toks[i].value.as_str(), "(" | "[") {
                    depth += 1;
                } else if matches!(toks[i].value.as_str(), ")" | "]") {
                    depth = depth.saturating_sub(1);
                }
                i += 1;
            }
            let mut def_toks: Vec<String> = toks[start..i].iter().map(|t| t.value.clone()).collect();
            if def_toks.last().map(|s| s.as_str()) == Some(";") {
                def_toks.pop();
            }
            defs.push((dname, def_toks));
            continue;
        }

        if kw == "witness" {
            i += 1;
            if i >= n || toks[i].kind != TokKind::Ident {
                return Err("expected witness name after `witness`".to_string());
            }
            let wname = toks[i].value.clone();
            i += 1;
            if i >= n || toks[i].value != ":" {
                return Err(format!("expected `:` after witness `{}`", wname));
            }
            i += 1;
            if i >= n || !matches!(toks[i].value.as_str(), "Nat" | "Int" | "Bool" | "ListInt") {
                let found = toks.get(i).map(|t| t.value.as_str()).unwrap_or("EOF");
                return Err(format!("unsupported witness type `{}` on `{}`", found, wname));
            }
            let wty = toks[i].value.clone();
            i += 1;
            if i >= n || toks[i].value != ":=" {
                return Err(format!("expected `:=` after witness `{}`", wname));
            }
            i += 1;
            let val_start = i;
            let mut depth = 0usize;
            while i < n && !(depth == 0 && is_top_keyword(&toks[i])) {
                if matches!(toks[i].value.as_str(), "(" | "[") {
                    depth += 1;
                } else if matches!(toks[i].value.as_str(), ")" | "]") {
                    depth = depth.saturating_sub(1);
                }
                i += 1;
            }
            if val_start >= i {
                return Err(format!("missing witness value for `{}`", wname));
            }
            witnesses.push((wname, wty));
            continue;
        }

        i += 1;
        if i >= n || toks[i].kind != TokKind::Ident {
            return Err(format!("expected obligation name after `{}`", kw));
        }
        let thm_name = toks[i].value.clone();
        i += 1;
        if i < n && toks[i].value == ":" {
            i += 1;
        }
        let header_start = i;
        let mut depth = 0usize;
        let mut body_idx = None;
        while i < n {
            let v = toks[i].value.as_str();
            if matches!(v, "(" | "[") {
                depth += 1;
            } else if matches!(v, ")" | "]") {
                depth = depth.saturating_sub(1);
            } else if depth == 0 && toks[i].kind == TokKind::Ident && matches!(v, "proof" | "by") {
                body_idx = Some(i);
                break;
            } else if depth == 0 && is_top_keyword(&toks[i]) {
                return Err(format!("obligation `{}` ended without `proof` or `by`", thm_name));
            }
            i += 1;
        }
        let body_kw_idx = body_idx
            .ok_or_else(|| format!("obligation `{}` missing `proof` or `by` body", thm_name))?;
        let header_tokens: Vec<String> = toks[header_start..body_kw_idx]
            .iter()
            .map(|t| t.value.clone())
            .collect();
        obligations.push((thm_name.clone(), header_tokens));

        if toks[body_kw_idx].value == "proof" {
            i = body_kw_idx + 1;
            let mut bdepth = 0usize;
            let mut found_end = false;
            while i < n {
                let v = toks[i].value.as_str();
                if matches!(v, "(" | "[") {
                    bdepth += 1;
                } else if matches!(v, ")" | "]") {
                    bdepth = bdepth.saturating_sub(1);
                } else if bdepth == 0 && toks[i].kind == TokKind::Ident && v == "end" {
                    i += 1;
                    found_end = true;
                    break;
                } else if bdepth == 0
                    && is_top_keyword(&toks[i])
                    && !(v == "witness" && toks[i - 1].value == "by")
                {
                    return Err(format!("missing `end` closing `proof` block of `{}`", thm_name));
                }
                i += 1;
            }
            if !found_end {
                return Err(format!("unterminated `proof` block in `{}`", thm_name));
            }
        } else {
            i = body_kw_idx + 1;
            if i >= n {
                return Err(format!("missing justification after `by` in `{}`", thm_name));
            }
            let tactic = toks[i].value.clone();
            i += 1;
            if i < n && toks[i].value == "(" {
                let mut pdepth = 1usize;
                i += 1;
                while i < n && pdepth > 0 {
                    if toks[i].value == "(" {
                        pdepth += 1;
                    } else if toks[i].value == ")" {
                        pdepth -= 1;
                    }
                    i += 1;
                }
                if pdepth != 0 {
                    return Err(format!(
                        "unterminated argument list after `by {}` in `{}`",
                        tactic, thm_name
                    ));
                }
            } else if tactic == "witness" {
                if i >= n || toks[i].kind != TokKind::Ident {
                    return Err(format!("missing witness name after `by witness` in `{}`", thm_name));
                }
                i += 1;
            }
        }
    }

    Ok(SpecSignature {
        module_name,
        defs,
        witnesses,
        obligations,
    })
}

pub fn verify_against_signature(cand_src: &str, expected: &SpecSignature) -> Result<(), String> {
    let cand = extract_signature(cand_src)
        .map_err(|e| format!("lexical/structural parse error: {}", e))?;

    if cand.module_name != expected.module_name {
        return Err(format!(
            "module name changed: expected `{}`, found `{}`",
            expected.module_name, cand.module_name
        ));
    }
    if cand.defs != expected.defs {
        return Err("def declarations modified, added, or removed".to_string());
    }

    let mut cand_w: HashMap<&str, &str> = HashMap::new();
    for (name, ty) in &cand.witnesses {
        if cand_w.insert(name.as_str(), ty.as_str()).is_some() {
            return Err(format!("duplicate witness declaration `{}`", name));
        }
    }
    for (wname, wty) in &expected.witnesses {
        match cand_w.get(wname.as_str()) {
            None => return Err(format!("locked witness `{}` was removed", wname)),
            Some(&actual_ty) if actual_ty != wty.as_str() => {
                return Err(format!(
                    "locked witness `{}` changed type from `{}` to `{}`",
                    wname, wty, actual_ty
                ));
            }
            Some(_) => {}
        }
    }

    if cand.obligations.len() != expected.obligations.len() {
        return Err(format!(
            "obligation count changed: expected {}, found {}",
            expected.obligations.len(),
            cand.obligations.len()
        ));
    }
    for ((exp_name, exp_hdr), (cand_name, cand_hdr)) in
        expected.obligations.iter().zip(cand.obligations.iter())
    {
        if cand_name != exp_name {
            return Err(format!(
                "obligation name/order changed: expected `{}`, found `{}`",
                exp_name, cand_name
            ));
        }
        if cand_hdr != exp_hdr {
            return Err(format!(
                "obligation header/statement modified in `{}`",
                exp_name
            ));
        }
    }

    Ok(())
}

pub fn check_witness_bounds(
    module: &crate::ast::Module,
    bounds: &[WitnessBoundSpec],
) -> (bool, String) {
    let mut defs: HashMap<String, &crate::ast::DefDecl> = HashMap::new();
    for item in &module.items {
        if let crate::ast::Item::Def(d) = item {
            defs.insert(d.name.clone(), d);
        }
    }
    let mut env: BTreeMap<String, crate::eval::Value> = BTreeMap::new();
    for item in &module.items {
        if let crate::ast::Item::Witness(w) = item {
            match crate::eval::eval_expr(&w.value, &env, &defs, 0) {
                Ok(val) => {
                    env.insert(w.name.clone(), val);
                }
                Err(err) => {
                    return (
                        false,
                        format!("failed to evaluate witness `{}`: {:?}", w.name, err),
                    );
                }
            }
        }
    }

    for b in bounds {
        let val = match env.get(&b.name) {
            Some(crate::eval::Value::Int(v)) => *v,
            Some(other) => {
                return (
                    false,
                    format!(
                        "witness `{}` evaluated to non-integer `{}`",
                        b.name,
                        other.display()
                    ),
                );
            }
            None => {
                return (false, format!("missing witness `{}`", b.name));
            }
        };
        if let Some(eq) = b.eq {
            if val != eq {
                return (
                    false,
                    format!(
                        "witness `{}` = {} failed sharpness bound (required == {})",
                        b.name, val, eq
                    ),
                );
            }
        }
        if let Some(min) = b.min {
            if val < min {
                return (
                    false,
                    format!(
                        "witness `{}` = {} failed sharpness bound (required >= {})",
                        b.name, val, min
                    ),
                );
            }
        }
        if let Some(max) = b.max {
            if val > max {
                return (
                    false,
                    format!(
                        "witness `{}` = {} failed sharpness bound (required <= {})",
                        b.name, val, max
                    ),
                );
            }
        }
    }
    (true, "witness sharpness bounds verified".to_string())
}
