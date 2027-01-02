pub mod algebra;
pub mod ast;
pub mod checker;
pub mod eval;
pub mod lean_emit;
pub mod lexer;
pub mod parser;
pub mod span;
pub mod spec_lock;

use std::env;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use checker::{check_module, lint_module, CheckReport, CheckStatus, LintReport, LintStatus};
use lexer::tokenize;
use parser::Parser;
use span::{escape_json, render_diagnostic, Diagnostic};

pub struct CheckOutcome {
    pub module: Option<ast::Module>,
    pub report: CheckReport,
}

pub struct LintOutcome {
    pub module: Option<ast::Module>,
    pub report: LintReport,
}

pub fn check_source(source: &str) -> CheckOutcome {
    let tokens = match tokenize(source) {
        Ok(toks) => toks,
        Err(diag) => {
            return CheckOutcome {
                module: None,
                report: failed_parse_report(vec![diag]),
            };
        }
    };
    let mut parser = Parser::new(tokens);
    let module = match parser.parse_module() {
        Ok(m) => m,
        Err(diag) => {
            return CheckOutcome {
                module: None,
                report: failed_parse_report(vec![diag]),
            };
        }
    };
    let report = check_module(&module);
    CheckOutcome {
        module: Some(module),
        report,
    }
}

pub fn lint_source(source: &str) -> LintOutcome {
    let tokens = match tokenize(source) {
        Ok(toks) => toks,
        Err(diag) => {
            return LintOutcome {
                module: None,
                report: failed_lint_parse_report(vec![diag]),
            };
        }
    };
    let mut parser = Parser::new(tokens);
    let module = match parser.parse_module() {
        Ok(m) => m,
        Err(diag) => {
            return LintOutcome {
                module: None,
                report: failed_lint_parse_report(vec![diag]),
            };
        }
    };
    let report = lint_module(&module);
    LintOutcome {
        module: Some(module),
        report,
    }
}

fn failed_parse_report(diagnostics: Vec<Diagnostic>) -> CheckReport {
    CheckReport {
        module_name: "<parse_error>".to_string(),
        status: CheckStatus::Failed,
        total_obligations: 0,
        proven_obligations: 0,
        unproven_obligations: 0,
        r_skeleton: 0.0,
        r_lemma: 0.0,
        r_final: 0.0,
        diagnostics,
    }
}

fn failed_lint_parse_report(diagnostics: Vec<Diagnostic>) -> LintReport {
    LintReport {
        module_name: "<parse_error>".to_string(),
        status: LintStatus::Invalid,
        total_obligations: 0,
        unproven_stubs: 0,
        diagnostics,
    }
}

pub fn format_report_human(filename: &str, source: &str, report: &CheckReport) -> String {
    let mut out = String::new();
    for diag in &report.diagnostics {
        out.push_str(&render_diagnostic(filename, source, diag));
        out.push('\n');
    }
    out.push_str(&format!(
        "summary[{}]: {} (obligations: {}/{} proven, {} unproven; errors: {}, warnings: {}; rewards: R_skeleton={:.2}, R_lemma={:.2}, R_final={:.2})\n",
        report.module_name,
        report.status.as_str(),
        report.proven_obligations,
        report.total_obligations,
        report.unproven_obligations,
        report.error_count(),
        report.warning_count(),
        report.r_skeleton,
        report.r_lemma,
        report.r_final,
    ));
    out
}

pub fn format_report_json(filename: &str, report: &CheckReport) -> String {
    let mut diags = Vec::with_capacity(report.diagnostics.len());
    for d in &report.diagnostics {
        let notes: Vec<String> = d.notes.iter().map(|n| escape_json(n)).collect();
        let help = match &d.help {
            Some(h) => escape_json(h),
            None => "null".to_string(),
        };
        diags.push(format!(
            "{{\"code\":{},\"severity\":{},\"message\":{},\"line\":{},\"col\":{},\"label\":{},\"notes\":[{}],\"help\":{}}}",
            escape_json(d.code),
            escape_json(d.severity.as_str()),
            escape_json(&d.message),
            d.span.line,
            d.span.col,
            escape_json(&d.label),
            notes.join(","),
            help
        ));
    }

    format!(
        "{{\"file\":{},\"module\":{},\"status\":{},\"total_obligations\":{},\"proven_obligations\":{},\"unproven_obligations\":{},\"errors\":{},\"warnings\":{},\"r_skeleton\":{:.4},\"r_lemma\":{:.4},\"r_final\":{:.4},\"diagnostics\":[{}]}}",
        escape_json(filename),
        escape_json(&report.module_name),
        escape_json(report.status.as_str()),
        report.total_obligations,
        report.proven_obligations,
        report.unproven_obligations,
        report.error_count(),
        report.warning_count(),
        report.r_skeleton,
        report.r_lemma,
        report.r_final,
        diags.join(",")
    )
}

pub fn format_lint_report_human(filename: &str, source: &str, report: &LintReport) -> String {
    let mut out = String::new();
    for diag in &report.diagnostics {
        out.push_str(&render_diagnostic(filename, source, diag));
        out.push('\n');
    }
    out.push_str(&format!(
        "lint[{}]: {} (obligations: {}, unproven_stubs: {}; {} syntax/type/shape errors — math & Lean 4 checked at final grade only)\n",
        report.module_name,
        report.status.as_str(),
        report.total_obligations,
        report.unproven_stubs,
        report.error_count(),
    ));
    out
}

pub fn format_lint_report_json(filename: &str, report: &LintReport) -> String {
    let mut diags = Vec::with_capacity(report.diagnostics.len());
    for d in &report.diagnostics {
        let notes: Vec<String> = d.notes.iter().map(|n| escape_json(n)).collect();
        let help = match &d.help {
            Some(h) => escape_json(h),
            None => "null".to_string(),
        };
        diags.push(format!(
            "{{\"code\":{},\"severity\":{},\"message\":{},\"line\":{},\"col\":{},\"label\":{},\"notes\":[{}],\"help\":{}}}",
            escape_json(d.code),
            escape_json(d.severity.as_str()),
            escape_json(&d.message),
            d.span.line,
            d.span.col,
            escape_json(&d.label),
            notes.join(","),
            help
        ));
    }

    format!(
        "{{\"file\":{},\"module\":{},\"mode\":\"lint\",\"status\":{},\"total_obligations\":{},\"unproven_stubs\":{},\"errors\":{},\"warnings\":{},\"diagnostics\":[{}]}}",
        escape_json(filename),
        escape_json(&report.module_name),
        escape_json(report.status.as_str()),
        report.total_obligations,
        report.unproven_stubs,
        report.error_count(),
        report.warning_count(),
        diags.join(",")
    )
}

pub fn find_lean_binary() -> Option<PathBuf> {
    if let Ok(explicit) = env::var("EFMC_LEAN_BIN") {
        let p = PathBuf::from(explicit);
        if p.is_file() {
            return Some(p);
        }
    }
    if Command::new("lean").arg("--version").output().is_ok() {
        return Some(PathBuf::from("lean"));
    }
    if let Ok(profile) = env::var("USERPROFILE") {
        let p = PathBuf::from(profile).join(".elan").join("bin").join("lean.exe");
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(home) = env::var("HOME") {
        let p = PathBuf::from(home).join(".elan").join("bin").join("lean");
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

pub fn verify_lean_source(lean_src: &str, strict_proven: bool) -> Result<String, String> {
    let lean_bin = find_lean_binary().ok_or_else(|| {
        "could not locate `lean` binary (checked EFMC_LEAN_BIN, PATH, and ~/.elan/bin)".to_string()
    })?;
    let timeout_secs: u64 = env::var("EFMC_LEAN_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(25);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_path = env::temp_dir().join(format!("efmc_verify_{}_{}.lean", std::process::id(), stamp));
    std::fs::write(&tmp_path, lean_src)
        .map_err(|e| format!("failed to write temporary Lean file: {}", e))?;

    let mut child = match Command::new(&lean_bin)
        .arg(&tmp_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = std::fs::remove_file(&tmp_path);
            return Err(format!("failed to invoke `{}`: {}", lean_bin.display(), e));
        }
    };

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let out_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut s) = stdout_pipe {
            let _ = s.read_to_end(&mut buf);
        }
        buf
    });
    let err_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut s) = stderr_pipe {
            let _ = s.read_to_end(&mut buf);
        }
        buf
    });

    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    let mut timed_out = false;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if Instant::now() >= deadline {
                    timed_out = true;
                    let _ = child.kill();
                    match child.wait() {
                        Ok(st) => break st,
                        Err(e) => {
                            let _ = std::fs::remove_file(&tmp_path);
                            return Err(format!("failed while reaping timed-out Lean process: {}", e));
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(&tmp_path);
                return Err(format!("failed waiting on Lean process: {}", e));
            }
        }
    };

    let stdout_bytes = out_handle.join().unwrap_or_default();
    let stderr_bytes = err_handle.join().unwrap_or_default();
    let _ = std::fs::remove_file(&tmp_path);

    if timed_out {
        return Err(format!(
            "Lean 4 kernel verification timed out after {}s",
            timeout_secs
        ));
    }

    let stdout = String::from_utf8_lossy(&stdout_bytes).to_string();
    let stderr = String::from_utf8_lossy(&stderr_bytes).to_string();

    if !status.success() {
        return Err(format!(
            "Lean 4 kernel verification failed:\n{}\n{}",
            stdout.trim(),
            stderr.trim()
        ));
    }
    if strict_proven && stdout.contains("sorryAx") {
        return Err(format!(
            "`--strict-proven` rejected proof because Lean `#print axioms` reported `sorryAx`:\n{}",
            stdout.trim()
        ));
    }
    Ok(stdout)
}
