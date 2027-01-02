use std::env;
use std::fs;
use std::path::Path;
use std::process;

use efmc_core::checker::{CheckStatus, LintStatus};
use efmc_core::lean_emit::emit_lean;
use efmc_core::lexer::tokenize;
use efmc_core::parser::Parser;
use efmc_core::span::render_diagnostic;
use efmc_core::{
    check_source, format_lint_report_human, format_lint_report_json, format_report_human,
    format_report_json, lint_source, verify_lean_source,
};

fn print_usage() {
    println!(
        "efmc 0.4.0 — English for Machines formal proof kernel\n\
         \n\
         USAGE:\n\
         \x20 efmc check <file.efm> [--json] [--strict-proven] [--lean-out <file.lean>] [--verify-lean]\n\
         \x20 efmc lint <file.efm> [--json]\n\
         \x20 efmc emit-lean <file.efm> [-o <file.lean>]"
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 2 && matches!(args[1].as_str(), "--help" | "-h") {
        print_usage();
        process::exit(0);
    }
    if args.len() == 2 && matches!(args[1].as_str(), "--version" | "-V") {
        println!("efmc 0.4.0");
        process::exit(0);
    }
    if args.len() < 3 {
        print_usage();
        process::exit(2);
    }

    match args[1].as_str() {
        "check" => run_check(&args[2..]),
        "lint" => run_lint(&args[2..]),
        "emit-lean" => run_emit_lean(&args[2..]),
        other => {
            eprintln!("error: unknown subcommand `{}`\n", other);
            print_usage();
            process::exit(2);
        }
    }
}

fn run_check(args: &[String]) {
    let mut path: Option<String> = None;
    let mut json = false;
    let mut strict_proven = false;
    let mut lean_out: Option<String> = None;
    let mut verify_lean = false;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => json = true,
            "--strict-proven" => strict_proven = true,
            "--verify-lean" => verify_lean = true,
            "--lean-out" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("error: `--lean-out` requires a path argument");
                    process::exit(2);
                }
                lean_out = Some(args[i].clone());
            }
            flag if flag.starts_with('-') => {
                eprintln!("error: unknown option `{}`", flag);
                process::exit(2);
            }
            arg => {
                if path.is_some() {
                    eprintln!("error: unexpected positional argument `{}`", arg);
                    process::exit(2);
                }
                path = Some(arg.to_string());
            }
        }
        i += 1;
    }

    let file_path = match path {
        Some(p) => p,
        None => {
            eprintln!("error: missing `<file.efm>` path");
            process::exit(2);
        }
    };

    let source = match fs::read_to_string(&file_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: failed to read `{}`: {}", file_path, e);
            process::exit(2);
        }
    };

    let outcome = check_source(&source);

    if let (Some(out_path), Some(module)) = (&lean_out, &outcome.module) {
        let lean_src = emit_lean(module);
        if let Some(parent) = Path::new(out_path).parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        if let Err(e) = fs::write(out_path, lean_src) {
            eprintln!("error: failed to write Lean output `{}`: {}", out_path, e);
            process::exit(2);
        }
    }

    if verify_lean {
        if let Some(module) = &outcome.module {
            let lean_src = emit_lean(module);
            if let Err(err) = verify_lean_source(&lean_src, strict_proven) {
                eprintln!("error: {}", err);
                process::exit(1);
            }
        }
    }

    if json {
        println!("{}", format_report_json(&file_path, &outcome.report));
    } else {
        print!("{}", format_report_human(&file_path, &source, &outcome.report));
    }

    let ok = match outcome.report.status {
        CheckStatus::Proven => true,
        CheckStatus::SkeletonVerified => !strict_proven,
        CheckStatus::Failed => false,
    };
    if !ok {
        process::exit(1);
    }
}

fn run_lint(args: &[String]) {
    let mut path: Option<String> = None;
    let mut json = false;

    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            flag if flag.starts_with('-') => {
                eprintln!("error: unknown option `{}`", flag);
                process::exit(2);
            }
            pos => {
                if path.is_some() {
                    eprintln!("error: unexpected positional argument `{}`", pos);
                    process::exit(2);
                }
                path = Some(pos.to_string());
            }
        }
    }

    let file_path = match path {
        Some(p) => p,
        None => {
            eprintln!("error: missing `<file.efm>` path");
            process::exit(2);
        }
    };

    let source = match fs::read_to_string(&file_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: failed to read `{}`: {}", file_path, e);
            process::exit(2);
        }
    };

    let outcome = lint_source(&source);

    if json {
        println!("{}", format_lint_report_json(&file_path, &outcome.report));
    } else {
        print!(
            "{}",
            format_lint_report_human(&file_path, &source, &outcome.report)
        );
    }

    if outcome.report.status != LintStatus::Valid {
        process::exit(1);
    }
}

fn run_emit_lean(args: &[String]) {
    let mut path: Option<String> = None;
    let mut out_path: Option<String> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "-o" | "--out" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("error: `-o` requires an output path");
                    process::exit(2);
                }
                out_path = Some(args[i].clone());
            }
            flag if flag.starts_with('-') => {
                eprintln!("error: unknown option `{}`", flag);
                process::exit(2);
            }
            arg => {
                if path.is_some() {
                    eprintln!("error: unexpected positional argument `{}`", arg);
                    process::exit(2);
                }
                path = Some(arg.to_string());
            }
        }
        i += 1;
    }

    let file_path = match path {
        Some(p) => p,
        None => {
            eprintln!("error: missing `<file.efm>` path");
            process::exit(2);
        }
    };
    let source = match fs::read_to_string(&file_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: failed to read `{}`: {}", file_path, e);
            process::exit(2);
        }
    };

    let tokens = match tokenize(&source) {
        Ok(t) => t,
        Err(d) => {
            eprint!("{}", render_diagnostic(&file_path, &source, &d));
            process::exit(1);
        }
    };
    let mut parser = Parser::new(tokens);
    let module = match parser.parse_module() {
        Ok(m) => m,
        Err(d) => {
            eprint!("{}", render_diagnostic(&file_path, &source, &d));
            process::exit(1);
        }
    };

    let lean_src = emit_lean(&module);
    if let Some(out) = out_path {
        if let Some(parent) = Path::new(&out).parent() {
            if !parent.as_os_str().is_empty() {
                let _ = fs::create_dir_all(parent);
            }
        }
        if let Err(e) = fs::write(&out, lean_src) {
            eprintln!("error: failed to write `{}`: {}", out, e);
            process::exit(2);
        }
    } else {
        print!("{}", lean_src);
    }
}
