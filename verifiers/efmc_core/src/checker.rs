use std::collections::{BTreeMap, HashMap, HashSet};

use crate::algebra::{
    check_cases_exhaustive_unbounded, check_cone_nonneg, check_linear, check_ring, check_sos,
    collect_equality_polys, collect_implied_zero_eqs, collect_nonneg_vars, cone_guaranteed_pos,
    eval_const_int, expr_mentions_var, expr_to_poly, extract_zero_conjuncts,
    find_from_poly_combination, format_poly, goals_algebraically_eq, poly_mul, poly_sub,
    reduce_poly_modulo, subst_exprs_in_expr, swap_vars_in_expr,
};
use crate::ast::*;
use crate::eval::{
    builtin_signatures, eval_expr, find_sidon_collision, find_sum_free_collision,
    infer_finite_domain, probe_obligation, EvalError, Value,
};
use crate::span::{Diagnostic, Span};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckStatus {
    Proven,
    SkeletonVerified,
    Failed,
}

impl CheckStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            CheckStatus::Proven => "PROVEN",
            CheckStatus::SkeletonVerified => "SKELETON_VERIFIED",
            CheckStatus::Failed => "FAILED",
        }
    }
}

#[derive(Debug, Clone)]
pub struct CheckReport {
    pub module_name: String,
    pub status: CheckStatus,
    pub total_obligations: usize,
    pub proven_obligations: usize,
    pub unproven_obligations: usize,
    pub r_skeleton: f64,
    pub r_lemma: f64,
    pub r_final: f64,
    pub diagnostics: Vec<Diagnostic>,
}

impl CheckReport {
    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| matches!(d.severity, crate::span::Severity::Error))
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| matches!(d.severity, crate::span::Severity::Warning))
            .count()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LintStatus {
    Valid,
    Invalid,
}

impl LintStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            LintStatus::Valid => "VALID",
            LintStatus::Invalid => "INVALID",
        }
    }
}

#[derive(Debug, Clone)]
pub struct LintReport {
    pub module_name: String,
    pub status: LintStatus,
    pub total_obligations: usize,
    pub unproven_stubs: usize,
    pub diagnostics: Vec<Diagnostic>,
}

impl LintReport {
    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| matches!(d.severity, crate::span::Severity::Error))
            .count()
    }

    pub fn warning_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| matches!(d.severity, crate::span::Severity::Warning))
            .count()
    }
}

fn levenshtein(a: &str, b: &str) -> usize {
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=bc.len()).collect();
    let mut cur = vec![0usize; bc.len() + 1];
    for (i, &ca) in ac.iter().enumerate() {
        cur[0] = i + 1;
        for (j, &cb) in bc.iter().enumerate() {
            let cost = usize::from(ca != cb);
            cur[j + 1] = (cur[j] + 1).min(prev[j + 1] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[bc.len()]
}

fn best_match<'a>(target: &str, candidates: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    candidates
        .filter_map(|c| {
            let d = levenshtein(target, c);
            if d <= 3.max(target.len() / 2) {
                Some((d, c))
            } else {
                None
            }
        })
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| c)
}

fn types_compatible(expected: Type, actual: Type) -> bool {
    expected == actual || (expected.is_numeric() && actual.is_numeric())
}

fn format_fn_sig(name: &str, params: &[Type], ret: Type) -> String {
    let ps: Vec<&str> = params.iter().map(|t| t.as_str()).collect();
    format!("{}({}) -> {}", name, ps.join(", "), ret.as_str())
}

fn typecheck_expr(
    expr: &Expr,
    vars: &BTreeMap<String, Type>,
    defs: &HashMap<String, &DefDecl>,
    witnesses: &HashMap<String, &WitnessDecl>,
) -> Result<Type, Diagnostic> {
    match &expr.kind {
        ExprKind::IntLit(v) => Ok(if *v >= 0 { Type::Nat } else { Type::Int }),
        ExprKind::BoolLit(_) => Ok(Type::Bool),
        ExprKind::Var(name) => {
            if let Some(&ty) = vars.get(name) {
                Ok(ty)
            } else if let Some(w) = witnesses.get(name) {
                Ok(w.ty)
            } else {
                let mut diag = Diagnostic::error(
                    "EFM0302",
                    format!("unknown identifier `{}`", name),
                    expr.span,
                    "not found in scope",
                );
                if let Some(sug) = best_match(
                    name,
                    vars.keys()
                        .map(|s| s.as_str())
                        .chain(witnesses.keys().map(|s| s.as_str())),
                ) {
                    diag = diag.with_help(format!("did you mean `{}`?", sug));
                }
                Err(diag)
            }
        }
        ExprKind::ListLit(items) => {
            for item in items {
                let ty = typecheck_expr(item, vars, defs, witnesses)?;
                if !ty.is_numeric() {
                    return Err(Diagnostic::error(
                        "EFM0002",
                        format!("list element must be `Int`/`Nat`, found `{}`", ty.as_str()),
                        item.span,
                        "invalid element type",
                    ));
                }
            }
            Ok(Type::ListInt)
        }
        ExprKind::Unary { op, expr: inner } => {
            let ty = typecheck_expr(inner, vars, defs, witnesses)?;
            match op {
                UnaryOp::Neg => {
                    if !ty.is_numeric() {
                        return Err(Diagnostic::error(
                            "EFM0002",
                            format!("cannot negate value of type `{}`", ty.as_str()),
                            expr.span,
                            "expected `Nat` or `Int`",
                        ));
                    }
                    Ok(Type::Int)
                }
                UnaryOp::Not => {
                    if ty != Type::Bool {
                        return Err(Diagnostic::error(
                            "EFM0002",
                            format!("`not` expects `Bool`, found `{}`", ty.as_str()),
                            expr.span,
                            "expected `Bool`",
                        ));
                    }
                    Ok(Type::Bool)
                }
            }
        }
        ExprKind::Binary { op, left, right } => {
            let lt = typecheck_expr(left, vars, defs, witnesses)?;
            let rt = typecheck_expr(right, vars, defs, witnesses)?;
            match op {
                BinaryOp::And | BinaryOp::Or | BinaryOp::Implies => {
                    if lt != Type::Bool || rt != Type::Bool {
                        return Err(Diagnostic::error(
                            "EFM0002",
                            format!(
                                "boolean operator `{}` requires `Bool` operands, found `{}` and `{}`",
                                op.symbol(),
                                lt.as_str(),
                                rt.as_str()
                            ),
                            expr.span,
                            "type mismatch",
                        ));
                    }
                    Ok(Type::Bool)
                }
                BinaryOp::Eq | BinaryOp::Ne => {
                    if !(lt == rt || (lt.is_numeric() && rt.is_numeric())) {
                        return Err(Diagnostic::error(
                            "EFM0002",
                            format!(
                                "cannot compare `{}` with `{}`",
                                lt.as_str(),
                                rt.as_str()
                            ),
                            expr.span,
                            "incompatible types",
                        ));
                    }
                    Ok(Type::Bool)
                }
                BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                    if !lt.is_numeric() || !rt.is_numeric() {
                        return Err(Diagnostic::error(
                            "EFM0002",
                            format!(
                                "ordering `{}` requires numeric operands, found `{}` and `{}`",
                                op.symbol(),
                                lt.as_str(),
                                rt.as_str()
                            ),
                            expr.span,
                            "expected `Nat` or `Int`",
                        ));
                    }
                    Ok(Type::Bool)
                }
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod | BinaryOp::Pow => {
                    if !lt.is_numeric() || !rt.is_numeric() {
                        return Err(Diagnostic::error(
                            "EFM0002",
                            format!(
                                "arithmetic `{}` requires numeric operands, found `{}` and `{}`",
                                op.symbol(),
                                lt.as_str(),
                                rt.as_str()
                            ),
                            expr.span,
                            "expected `Nat` or `Int`",
                        ));
                    }
                    if matches!(op, BinaryOp::Add | BinaryOp::Mul | BinaryOp::Pow)
                        && lt == Type::Nat
                        && rt == Type::Nat
                    {
                        Ok(Type::Nat)
                    } else {
                        Ok(Type::Int)
                    }
                }
            }
        }
        ExprKind::Call {
            name,
            name_span,
            args,
        } => {
            if let Some(&(bname, param_tys, ret_ty)) = builtin_signatures()
                .iter()
                .find(|(bn, _, _)| *bn == name)
            {
                if args.len() != param_tys.len() {
                    return Err(Diagnostic::error(
                        "EFM0002",
                        format!(
                            "builtin `{}` expects {} argument(s), found {}",
                            bname,
                            param_tys.len(),
                            args.len()
                        ),
                        expr.span,
                        "wrong arity",
                    ));
                }
                for (arg, &exp) in args.iter().zip(param_tys.iter()) {
                    let act = typecheck_expr(arg, vars, defs, witnesses)?;
                    if !types_compatible(exp, act) {
                        return Err(Diagnostic::error(
                            "EFM0002",
                            format!(
                                "argument to `{}` expected `{}`, found `{}`",
                                bname,
                                exp.as_str(),
                                act.as_str()
                            ),
                            arg.span,
                            "type mismatch",
                        ));
                    }
                }
                return Ok(ret_ty);
            }

            if let Some(def) = defs.get(name) {
                if args.len() != def.params.len() {
                    return Err(Diagnostic::error(
                        "EFM0002",
                        format!(
                            "function `{}` expects {} argument(s), found {}",
                            name,
                            def.params.len(),
                            args.len()
                        ),
                        expr.span,
                        "wrong arity",
                    ));
                }
                for (arg, (_, pty, _)) in args.iter().zip(def.params.iter()) {
                    let act = typecheck_expr(arg, vars, defs, witnesses)?;
                    if !types_compatible(*pty, act) {
                        return Err(Diagnostic::error(
                            "EFM0002",
                            format!(
                                "argument to `{}` expected `{}`, found `{}`",
                                name,
                                pty.as_str(),
                                act.as_str()
                            ),
                            arg.span,
                            "type mismatch",
                        ));
                    }
                }
                return Ok(def.ret_ty);
            }

            let all_names = builtin_signatures()
                .iter()
                .map(|(n, _, _)| *n)
                .chain(defs.keys().map(|s| s.as_str()));
            let mut diag = Diagnostic::error(
                "EFM0302",
                format!("unknown function `{}`", name),
                *name_span,
                "not declared in module or prelude",
            );
            if let Some(sug) = best_match(name, all_names) {
                let sig = if let Some(&(bn, pts, rt)) =
                    builtin_signatures().iter().find(|(n, _, _)| *n == sug)
                {
                    format_fn_sig(bn, pts, rt)
                } else if let Some(d) = defs.get(sug) {
                    let pts: Vec<Type> = d.params.iter().map(|(_, t, _)| *t).collect();
                    format_fn_sig(&d.name, &pts, d.ret_ty)
                } else {
                    sug.to_string()
                };
                diag = diag.with_help(format!("did you mean `{}`?", sig));
            }
            Err(diag)
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            let ct = typecheck_expr(cond, vars, defs, witnesses)?;
            if ct != Type::Bool {
                return Err(Diagnostic::error(
                    "EFM0002",
                    format!("`if` condition must be `Bool`, found `{}`", ct.as_str()),
                    cond.span,
                    "expected `Bool`",
                ));
            }
            let tt = typecheck_expr(then_branch, vars, defs, witnesses)?;
            let et = typecheck_expr(else_branch, vars, defs, witnesses)?;
            if tt == et {
                Ok(tt)
            } else if tt.is_numeric() && et.is_numeric() {
                Ok(Type::Int)
            } else {
                Err(Diagnostic::error(
                    "EFM0002",
                    format!(
                        "`if` branches have incompatible types `{}` and `{}`",
                        tt.as_str(),
                        et.as_str()
                    ),
                    expr.span,
                    "branch type mismatch",
                ))
            }
        }
    }
}

fn find_witness_failure_detail(
    expr: &Expr,
    env: &BTreeMap<String, Value>,
    defs: &HashMap<String, &DefDecl>,
) -> Option<String> {
    match &expr.kind {
        ExprKind::Binary {
            op: BinaryOp::And,
            left,
            right,
        } => {
            if matches!(eval_expr(left, env, defs, 0), Ok(Value::Bool(false))) {
                find_witness_failure_detail(left, env, defs)
            } else {
                find_witness_failure_detail(right, env, defs)
            }
        }
        ExprKind::Call { name, args, .. } if name == "is_sidon" && args.len() == 1 => {
            if let Ok(Value::ListInt(xs)) = eval_expr(&args[0], env, defs, 0) {
                find_sidon_collision(&xs).map(|msg| format!("Sidon collision: {}", msg))
            } else {
                None
            }
        }
        ExprKind::Call { name, args, .. } if name == "is_sum_free" && args.len() == 1 => {
            if let Ok(Value::ListInt(xs)) = eval_expr(&args[0], env, defs, 0) {
                find_sum_free_collision(&xs).map(|msg| format!("sum-free collision: {}", msg))
            } else {
                None
            }
        }
        ExprKind::Binary { op, left, right } if op.is_comparison() => {
            if let (Ok(lv), Ok(rv)) = (eval_expr(left, env, defs, 0), eval_expr(right, env, defs, 0))
            {
                Some(format!(
                    "`{}` evaluated to `false` (LHS = {}, RHS = {})",
                    expr.canonical_text(),
                    lv.display(),
                    rv.display()
                ))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn subst_var(expr: &Expr, target: &str, replacement: &Expr) -> Expr {
    let kind = match &expr.kind {
        ExprKind::IntLit(v) => ExprKind::IntLit(*v),
        ExprKind::BoolLit(b) => ExprKind::BoolLit(*b),
        ExprKind::Var(n) => {
            if n == target {
                replacement.kind.clone()
            } else {
                ExprKind::Var(n.clone())
            }
        }
        ExprKind::ListLit(items) => ExprKind::ListLit(
            items
                .iter()
                .map(|i| subst_var(i, target, replacement))
                .collect(),
        ),
        ExprKind::Unary { op, expr: inner } => ExprKind::Unary {
            op: *op,
            expr: Box::new(subst_var(inner, target, replacement)),
        },
        ExprKind::Binary { op, left, right } => ExprKind::Binary {
            op: *op,
            left: Box::new(subst_var(left, target, replacement)),
            right: Box::new(subst_var(right, target, replacement)),
        },
        ExprKind::Call {
            name,
            name_span,
            args,
        } => ExprKind::Call {
            name: name.clone(),
            name_span: *name_span,
            args: args
                .iter()
                .map(|a| subst_var(a, target, replacement))
                .collect(),
        },
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => ExprKind::If {
            cond: Box::new(subst_var(cond, target, replacement)),
            then_branch: Box::new(subst_var(then_branch, target, replacement)),
            else_branch: Box::new(subst_var(else_branch, target, replacement)),
        },
    };
    Expr {
        kind,
        span: expr.span,
    }
}

fn expr_contains_zero_guard(expr: &Expr, var: &str) -> bool {
    match &expr.kind {
        ExprKind::Binary {
            op: BinaryOp::And,
            left,
            right,
        } => expr_contains_zero_guard(left, var) || expr_contains_zero_guard(right, var),
        ExprKind::Binary {
            op: BinaryOp::Eq,
            left,
            right,
        } => {
            matches!((&left.kind, &right.kind), (ExprKind::Var(v), ExprKind::IntLit(0)) if v == var)
                || matches!((&left.kind, &right.kind), (ExprKind::IntLit(0), ExprKind::Var(v)) if v == var)
        }
        ExprKind::Binary {
            op: BinaryOp::Le,
            left,
            right,
        } => {
            matches!((&left.kind, &right.kind), (ExprKind::Var(v), ExprKind::IntLit(0)) if v == var)
        }
        ExprKind::Binary {
            op: BinaryOp::Ge,
            left,
            right,
        } => {
            matches!((&left.kind, &right.kind), (ExprKind::IntLit(0), ExprKind::Var(v)) if v == var)
        }
        _ => false,
    }
}

/// Returns true iff `expr` is strictly equivalent to `var >= 1` (for `var: Nat`),
/// ensuring backward `n - 1 -> n` induction covers every positive `Nat` without gaps.
pub(crate) fn expr_is_positive_nat_guard(expr: &Expr, var: &str) -> bool {
    match &expr.kind {
        ExprKind::Binary {
            op: BinaryOp::And,
            left,
            right,
        } => expr_is_positive_nat_guard(left, var) && expr_is_positive_nat_guard(right, var),
        ExprKind::Binary {
            op: BinaryOp::Ge,
            left,
            right,
        } => {
            matches!((&left.kind, &right.kind), (ExprKind::Var(v), ExprKind::IntLit(1)) if v == var)
        }
        ExprKind::Binary {
            op: BinaryOp::Le,
            left,
            right,
        } => {
            matches!((&left.kind, &right.kind), (ExprKind::IntLit(1), ExprKind::Var(v)) if v == var)
        }
        ExprKind::Binary {
            op: BinaryOp::Gt,
            left,
            right,
        } => {
            matches!((&left.kind, &right.kind), (ExprKind::Var(v), ExprKind::IntLit(0)) if v == var)
        }
        ExprKind::Binary {
            op: BinaryOp::Lt,
            left,
            right,
        } => {
            matches!((&left.kind, &right.kind), (ExprKind::IntLit(0), ExprKind::Var(v)) if v == var)
        }
        ExprKind::Binary {
            op: BinaryOp::Ne,
            left,
            right,
        } => {
            matches!((&left.kind, &right.kind), (ExprKind::Var(v), ExprKind::IntLit(0)) if v == var)
                || matches!((&left.kind, &right.kind), (ExprKind::IntLit(0), ExprKind::Var(v)) if v == var)
        }
        _ => false,
    }
}

fn split_conjunctions<'a>(expr: &'a Expr, out: &mut Vec<&'a Expr>) {
    match &expr.kind {
        ExprKind::Binary {
            op: BinaryOp::And,
            left,
            right,
        } => {
            split_conjunctions(left, out);
            split_conjunctions(right, out);
        }
        _ => out.push(expr),
    }
}

pub fn build_active_scope<'a>(
    outer_givens: &'a [GivenBinding],
    outer_guards: &'a [Expr],
    outer_assumes: &'a [AssumeDecl],
    inner_givens: &'a [GivenBinding],
    inner_guards: &'a [Expr],
    inner_assumes: &'a [AssumeDecl],
) -> (Vec<GivenBinding>, Vec<&'a Expr>) {
    let mut merged_givens: Vec<GivenBinding> = Vec::new();
    let mut shadowed = std::collections::HashSet::new();
    for g in inner_givens {
        shadowed.insert(g.name.clone());
    }
    let mut preds: Vec<&'a Expr> = Vec::new();
    for g in outer_givens {
        if !shadowed.contains(&g.name) {
            merged_givens.push(g.clone());
            if let Some(guard) = &g.guard {
                preds.push(guard);
            }
        }
    }
    for g in inner_givens {
        merged_givens.push(g.clone());
        if let Some(guard) = &g.guard {
            preds.push(guard);
        }
    }
    for e in outer_guards {
        preds.push(e);
    }
    for e in inner_guards {
        preds.push(e);
    }
    for a in outer_assumes {
        preds.push(&a.expr);
    }
    for a in inner_assumes {
        preds.push(&a.expr);
    }
    (merged_givens, preds)
}

fn sos_claim_ref<'a>(
    cert: &'a Expr,
    vars: &BTreeMap<String, Type>,
    witnesses: &HashMap<String, &WitnessDecl>,
    known_claims: &HashSet<&str>,
) -> Option<&'a str> {
    if let ExprKind::Var(name) = &cert.kind {
        if !vars.contains_key(name)
            && !witnesses.contains_key(name)
            && known_claims.contains(name.as_str())
        {
            return Some(name.as_str());
        }
    }
    None
}

fn typecheck_justification(
    just: &Justification,
    vars: &BTreeMap<String, Type>,
    defs: &HashMap<String, &DefDecl>,
    witnesses: &HashMap<String, &WitnessDecl>,
    known_claims: &HashSet<&str>,
    diagnostics: &mut Vec<Diagnostic>,
) -> bool {
    match just {
        Justification::Sos(cert) => {
            if sos_claim_ref(cert, vars, witnesses, known_claims).is_some() {
                return true;
            }
            match typecheck_expr(cert, vars, defs, witnesses) {
            Ok(ty) => {
                if !ty.is_numeric() {
                    diagnostics.push(Diagnostic::error(
                        "EFM0002",
                        format!("`by sos` certificate must be numeric, found `{}`", ty.as_str()),
                        cert.span,
                        "expected `Nat` or `Int`",
                    ));
                    false
                } else {
                    true
                }
            }
            Err(d) => {
                diagnostics.push(d);
                false
            }
            }
        }
        Justification::PosMul { multiplier, .. } => {
            match typecheck_expr(multiplier, vars, defs, witnesses) {
                Ok(ty) => {
                    if !ty.is_numeric() {
                        diagnostics.push(Diagnostic::error(
                            "EFM0002",
                            format!(
                                "`by pos_mul` multiplier must be numeric, found `{}`",
                                ty.as_str()
                            ),
                            multiplier.span,
                            "expected `Nat` or `Int`",
                        ));
                        false
                    } else {
                        true
                    }
                }
                Err(d) => {
                    diagnostics.push(d);
                    false
                }
            }
        }
        _ => true,
    }
}

pub fn check_module(module: &Module) -> CheckReport {
    let mut defs: HashMap<String, &DefDecl> = HashMap::new();
    let mut witnesses: HashMap<String, &WitnessDecl> = HashMap::new();
    let mut diagnostics: Vec<Diagnostic> = Vec::new();

    for item in &module.items {
        match item {
            Item::Def(d) => {
                defs.insert(d.name.clone(), d);
            }
            Item::Witness(w) => {
                witnesses.insert(w.name.clone(), w);
            }
            Item::Theorem(_) => {}
        }
    }

    // Typecheck defs
    for item in &module.items {
        if let Item::Def(d) = item {
            let mut vars = BTreeMap::new();
            for (pn, pt, _) in &d.params {
                vars.insert(pn.clone(), *pt);
            }
            match typecheck_expr(&d.body, &vars, &defs, &witnesses) {
                Ok(actual) => {
                    if !types_compatible(d.ret_ty, actual) {
                        diagnostics.push(Diagnostic::error(
                            "EFM0002",
                            format!(
                                "def `{}` declared return type `{}` but body has type `{}`",
                                d.name,
                                d.ret_ty.as_str(),
                                actual.as_str()
                            ),
                            d.body.span,
                            "return type mismatch",
                        ));
                    }
                }
                Err(diag) => diagnostics.push(diag),
            }
        }
    }

    // Typecheck & evaluate witnesses
    let mut witness_env: BTreeMap<String, Value> = BTreeMap::new();
    for item in &module.items {
        if let Item::Witness(w) = item {
            let empty = BTreeMap::new();
            match typecheck_expr(&w.value, &empty, &defs, &witnesses) {
                Ok(actual) => {
                    if !types_compatible(w.ty, actual) {
                        diagnostics.push(Diagnostic::error(
                            "EFM0002",
                            format!(
                                "witness `{}` declared type `{}` but value has type `{}`",
                                w.name,
                                w.ty.as_str(),
                                actual.as_str()
                            ),
                            w.value.span,
                            "witness type mismatch",
                        ));
                    } else {
                        match eval_expr(&w.value, &witness_env, &defs, 0) {
                            Ok(val) => {
                                witness_env.insert(w.name.clone(), val);
                            }
                            Err(EvalError::Overflow) => diagnostics.push(Diagnostic::error(
                                "EFM0206",
                                format!("witness `{}` overflowed during evaluation", w.name),
                                w.value.span,
                                "overflow",
                            )),
                            Err(EvalError::Runtime(msg)) => diagnostics.push(Diagnostic::error(
                                "EFM0206",
                                format!("witness `{}` failed to evaluate: {}", w.name, msg),
                                w.value.span,
                                "evaluation error",
                            )),
                        }
                    }
                }
                Err(diag) => diagnostics.push(diag),
            }
        }
    }

    let mut total_obligations = 0usize;
    let mut proven_obligations = 0usize;
    let mut unproven_obligations = 0usize;

    for item in &module.items {
        let thm = match item {
            Item::Theorem(t) => t,
            _ => continue,
        };

        // Typecheck theorem header
        let mut thm_vars = BTreeMap::new();
        for g in &thm.givens {
            thm_vars.insert(g.name.clone(), g.ty);
            if let Some(guard) = &g.guard {
                if let Err(d) = typecheck_expr(guard, &thm_vars, &defs, &witnesses) {
                    diagnostics.push(d);
                }
            }
        }
        for eg in &thm.extra_guards {
            if let Err(d) = typecheck_expr(eg, &thm_vars, &defs, &witnesses) {
                diagnostics.push(d);
            }
        }
        for a in &thm.assumes {
            if let Err(d) = typecheck_expr(&a.expr, &thm_vars, &defs, &witnesses) {
                diagnostics.push(d);
            }
        }
        if let Err(d) = typecheck_expr(&thm.goal, &thm_vars, &defs, &witnesses) {
            diagnostics.push(d);
        }

        let mut claim_map: HashMap<String, (&ClaimDecl, bool)> = HashMap::new();

        for claim in &thm.claims {
            total_obligations += 1;
            let mut claim_vars = thm_vars.clone();
            let mut type_ok = true;

            for g in &claim.givens {
                claim_vars.insert(g.name.clone(), g.ty);
                if let Some(guard) = &g.guard {
                    if let Err(d) = typecheck_expr(guard, &claim_vars, &defs, &witnesses) {
                        diagnostics.push(d);
                        type_ok = false;
                    }
                }
            }
            for eg in &claim.extra_guards {
                if let Err(d) = typecheck_expr(eg, &claim_vars, &defs, &witnesses) {
                    diagnostics.push(d);
                    type_ok = false;
                }
            }
            for a in &claim.assumes {
                if let Err(d) = typecheck_expr(&a.expr, &claim_vars, &defs, &witnesses) {
                    diagnostics.push(d);
                    type_ok = false;
                }
            }
            if let Err(d) = typecheck_expr(&claim.goal, &claim_vars, &defs, &witnesses) {
                diagnostics.push(d);
                type_ok = false;
            }
            let known_claims: HashSet<&str> = claim_map.keys().map(|s| s.as_str()).collect();
            if !typecheck_justification(
                &claim.justification,
                &claim_vars,
                &defs,
                &witnesses,
                &known_claims,
                &mut diagnostics,
            ) {
                type_ok = false;
            }

            if !type_ok {
                claim_map.insert(claim.name.clone(), (claim, false));
                continue;
            }

            let (active_givens, active_preds) = build_active_scope(
                &thm.givens,
                &thm.extra_guards,
                &thm.assumes,
                &claim.givens,
                &claim.extra_guards,
                &claim.assumes,
            );

            // Specialized Witness check before generic Pass 1 so witness failures emit EFM0206 with collision details
            if let Justification::Witness(wnames) = &claim.justification {
                match verify_witness_obligation(
                    wnames,
                    &claim.goal,
                    claim.goal_span,
                    &witnesses,
                    &witness_env,
                    &defs,
                ) {
                    Ok(()) => {
                        proven_obligations += 1;
                        claim_map.insert(claim.name.clone(), (claim, true));
                    }
                    Err(d) => {
                        diagnostics.push(d);
                        claim_map.insert(claim.name.clone(), (claim, false));
                    }
                }
                continue;
            }

            // Pass 1: Falsification + Non-vacuity
            let probe = probe_obligation(
                &active_givens,
                &active_preds,
                &claim.goal,
                &witness_env,
                &defs,
            );

            if !active_givens.is_empty() && probe.assumption_hits == 0 {
                diagnostics.push(
                    Diagnostic::error(
                        "EFM0401",
                        format!(
                            "claim `{}` has vacuous assumptions (0 of {} probes satisfied hypotheses)",
                            claim.name, probe.tested
                        ),
                        claim.name_span,
                        "contradictory or unsatisfiable `where`/`assume` constraints",
                    )
                    .with_help("relax or fix contradictory `where`/`assume` clauses"),
                );
                claim_map.insert(claim.name.clone(), (claim, false));
                continue;
            }

            if let Some(cex) = probe.counterexample {
                let assign: Vec<String> = cex
                    .assignment
                    .iter()
                    .map(|(k, v)| format!("{} = {}", k, v))
                    .collect();
                let where_str = if assign.is_empty() {
                    "ground evaluation".to_string()
                } else {
                    assign.join(", ")
                };
                let label = match &cex.detail {
                    Some(d) => format!("refuted at {}: {}", where_str, d),
                    None => format!("refuted at {}", where_str),
                };
                diagnostics.push(
                    Diagnostic::error(
                        "EFM0101",
                        format!("claim `{}` is FALSE (certified counterexample)", claim.name),
                        claim.goal_span,
                        label,
                    )
                    .with_note(format!(
                        "falsified during Pass 1 over {} test states",
                        probe.tested
                    ))
                    .with_help("revise the claim statement or tighten its `where` hypotheses"),
                );
                claim_map.insert(claim.name.clone(), (claim, false));
                continue;
            }

            // Pass 2: Proof justification
            let pass2 = verify_justification(
                &claim.justification,
                claim.just_span,
                &claim.goal,
                claim.goal_span,
                &active_givens,
                &active_preds,
                &witnesses,
                &witness_env,
                &defs,
                &claim_map,
            );
            match pass2 {
                Ok(is_proven) => {
                    if is_proven {
                        proven_obligations += 1;
                    } else {
                        unproven_obligations += 1;
                        diagnostics.push(
                            Diagnostic::warning(
                                "EFM0501",
                                format!(
                                    "unproven obligation `{}` in `{}`",
                                    claim.name, thm.name
                                ),
                                claim.just_span,
                                "open frontier lemma (empirically unfalsified, non-vacuous)",
                            )
                            .with_note(format!(
                                "survived {} non-vacuous probe states ({} matching hypotheses)",
                                probe.tested, probe.assumption_hits
                            ))
                            .with_help(
                                "replace `by unproven` with `by sos(...)`, `by ring`, `by linear`, or sub-claims",
                            ),
                        );
                    }
                    claim_map.insert(claim.name.clone(), (claim, true));
                }
                Err(d) => {
                    diagnostics.push(d);
                    claim_map.insert(claim.name.clone(), (claim, false));
                }
            }
        }

        // Now verify theorem `conclude`
        total_obligations += 1;
        let known_claims: HashSet<&str> = claim_map.keys().map(|s| s.as_str()).collect();
        let conclude_type_ok = typecheck_justification(
            &thm.conclude,
            &thm_vars,
            &defs,
            &witnesses,
            &known_claims,
            &mut diagnostics,
        );
        let (thm_givens, thm_preds) = build_active_scope(
            &[],
            &[],
            &[],
            &thm.givens,
            &thm.extra_guards,
            &thm.assumes,
        );

        if let Justification::Witness(wnames) = &thm.conclude {
            match verify_witness_obligation(
                wnames,
                &thm.goal,
                thm.goal_span,
                &witnesses,
                &witness_env,
                &defs,
            ) {
                Ok(()) => proven_obligations += 1,
                Err(d) => diagnostics.push(d),
            }
            continue;
        }

        let probe = probe_obligation(
            &thm_givens,
            &thm_preds,
            &thm.goal,
            &witness_env,
            &defs,
        );
        if !thm_givens.is_empty() && probe.assumption_hits == 0 {
            diagnostics.push(Diagnostic::error(
                "EFM0401",
                format!(
                    "theorem `{}` has vacuous assumptions (0 of {} probes satisfied hypotheses)",
                    thm.name, probe.tested
                ),
                thm.name_span,
                "unsatisfiable hypotheses",
            ));
            continue;
        }
        if let Some(cex) = probe.counterexample {
            let assign: Vec<String> = cex
                .assignment
                .iter()
                .map(|(k, v)| format!("{} = {}", k, v))
                .collect();
            let where_str = if assign.is_empty() {
                "ground evaluation".to_string()
            } else {
                assign.join(", ")
            };
            let label = match &cex.detail {
                Some(d) => format!("refuted at {}: {}", where_str, d),
                None => format!("refuted at {}", where_str),
            };
            diagnostics.push(
                Diagnostic::error(
                    "EFM0101",
                    format!("theorem `{}` is FALSE (certified counterexample)", thm.name),
                    thm.goal_span,
                    label,
                )
                .with_help("fix the theorem statement or domain hypotheses before proving"),
            );
            continue;
        }

        if !conclude_type_ok {
            continue;
        }

        match verify_justification(
            &thm.conclude,
            thm.conclude_span,
            &thm.goal,
            thm.goal_span,
            &thm_givens,
            &thm_preds,
            &witnesses,
            &witness_env,
            &defs,
            &claim_map,
        ) {
            Ok(is_proven) => {
                if is_proven {
                    proven_obligations += 1;
                } else {
                    unproven_obligations += 1;
                    diagnostics.push(Diagnostic::warning(
                        "EFM0501",
                        format!("theorem `{}` relies on `by unproven`", thm.name),
                        thm.conclude_span,
                        "open frontier obligation",
                    ));
                }
            }
            Err(d) => diagnostics.push(d),
        }
    }

    let errors = diagnostics
        .iter()
        .filter(|d| matches!(d.severity, crate::span::Severity::Error))
        .count();

    let (status, r_skeleton, r_lemma, r_final) = if errors > 0 {
        (CheckStatus::Failed, 0.0, 0.0, 0.0)
    } else if unproven_obligations > 0 {
        let frac = if total_obligations > 0 {
            proven_obligations as f64 / total_obligations as f64
        } else {
            0.0
        };
        (CheckStatus::SkeletonVerified, 1.0, frac, 0.0)
    } else if total_obligations > 0 {
        (CheckStatus::Proven, 1.0, 1.0, 1.0)
    } else {
        (CheckStatus::Proven, 1.0, 1.0, 1.0)
    };

    CheckReport {
        module_name: module.name.clone(),
        status,
        total_obligations,
        proven_obligations,
        unproven_obligations,
        r_skeleton,
        r_lemma,
        r_final,
        diagnostics,
    }
}

fn normalized_guard_key(expr: &Expr) -> String {
    match &expr.kind {
        ExprKind::Binary { op, left, right } => match op {
            BinaryOp::Le => format!("({} <= {})", left.canonical_text(), right.canonical_text()),
            BinaryOp::Ge => format!("({} <= {})", right.canonical_text(), left.canonical_text()),
            BinaryOp::Lt => format!("({} < {})", left.canonical_text(), right.canonical_text()),
            BinaryOp::Gt => format!("({} < {})", right.canonical_text(), left.canonical_text()),
            BinaryOp::Eq => {
                let l = left.canonical_text();
                let r = right.canonical_text();
                if l <= r {
                    format!("({} == {})", l, r)
                } else {
                    format!("({} == {})", r, l)
                }
            }
            BinaryOp::Ne => {
                let l = left.canonical_text();
                let r = right.canonical_text();
                if l <= r {
                    format!("({} != {})", l, r)
                } else {
                    format!("({} != {})", r, l)
                }
            }
            _ => expr.canonical_text(),
        },
        _ => expr.canonical_text(),
    }
}

fn is_nat_lower_bound_trivial(conj: &Expr, enclosing_givens: &[GivenBinding]) -> bool {
    let is_nat_var = |e: &Expr| -> bool {
        if let ExprKind::Var(name) = &e.kind {
            enclosing_givens
                .iter()
                .rev()
                .find(|g| g.name == *name)
                .map(|g| g.ty == Type::Nat)
                .unwrap_or(false)
        } else {
            false
        }
    };
    match &conj.kind {
        ExprKind::BoolLit(true) => true,
        ExprKind::Binary { op, left, right } => match op {
            BinaryOp::Ge => {
                is_nat_var(left) && eval_const_int(right).map(|k| k <= 0).unwrap_or(false)
            }
            BinaryOp::Le => {
                is_nat_var(right) && eval_const_int(left).map(|k| k <= 0).unwrap_or(false)
            }
            BinaryOp::Gt => {
                is_nat_var(left) && eval_const_int(right).map(|k| k < 0).unwrap_or(false)
            }
            BinaryOp::Lt => {
                is_nat_var(right) && eval_const_int(left).map(|k| k < 0).unwrap_or(false)
            }
            _ => false,
        },
        _ => false,
    }
}

fn guard_expr_trivially_entailed(
    guard: &Expr,
    sub_map: &HashMap<String, Expr>,
    enclosing_givens: &[GivenBinding],
    enclosing_pred_keys: &HashSet<String>,
) -> bool {
    let instantiated = if sub_map.is_empty() {
        guard.clone()
    } else {
        subst_exprs_in_expr(guard, sub_map)
    };
    let mut conjuncts = Vec::new();
    split_conjunctions(&instantiated, &mut conjuncts);
    conjuncts.into_iter().all(|conj| {
        is_nat_lower_bound_trivial(conj, enclosing_givens)
            || enclosing_pred_keys.contains(&normalized_guard_key(conj))
    })
}

pub(crate) fn resolve_from_claim_instantiation(
    cdecl: &ClaimDecl,
    enclosing_givens: &[GivenBinding],
    enclosing_preds: &[&Expr],
) -> Option<Vec<(String, GivenBinding)>> {
    if !cdecl.assumes.is_empty() {
        return None;
    }
    let pairs = if cdecl.givens.is_empty() {
        Vec::new()
    } else {
        let mut exact_pairs = Vec::with_capacity(cdecl.givens.len());
        let mut all_exact = true;
        for cg in &cdecl.givens {
            let Some(outer) = enclosing_givens.iter().rev().find(|og| og.name == cg.name) else {
                all_exact = false;
                break;
            };
            let compatible = cg.ty == outer.ty || (cg.ty == Type::Int && outer.ty == Type::Nat);
            if !compatible {
                return None;
            }
            exact_pairs.push((cg.name.clone(), outer.clone()));
        }
        if all_exact {
            exact_pairs
        } else {
            if cdecl.givens.len() != enclosing_givens.len() {
                return None;
            }
            let mut seen_names = std::collections::HashSet::with_capacity(cdecl.givens.len());
            let mut pos_pairs = Vec::with_capacity(cdecl.givens.len());
            for (cg, outer) in cdecl.givens.iter().zip(enclosing_givens.iter()) {
                if !seen_names.insert(cg.name.as_str()) {
                    return None;
                }
                let compatible = cg.ty == outer.ty || (cg.ty == Type::Int && outer.ty == Type::Nat);
                if !compatible {
                    return None;
                }
                pos_pairs.push((cg.name.clone(), outer.clone()));
            }
            pos_pairs
        }
    };

    let has_local_guards =
        !cdecl.extra_guards.is_empty() || cdecl.givens.iter().any(|cg| cg.guard.is_some());
    if has_local_guards {
        let mut sub_map: HashMap<String, Expr> = HashMap::new();
        for (cg_name, outer) in &pairs {
            if cg_name != &outer.name {
                sub_map.insert(
                    cg_name.clone(),
                    Expr {
                        kind: ExprKind::Var(outer.name.clone()),
                        span: cdecl.goal.span,
                    },
                );
            }
        }
        let mut enclosing_pred_keys = HashSet::new();
        for pred in enclosing_preds {
            let mut p_conjs = Vec::new();
            split_conjunctions(pred, &mut p_conjs);
            for pc in p_conjs {
                enclosing_pred_keys.insert(normalized_guard_key(pc));
            }
        }
        for cg in &cdecl.givens {
            if let Some(guard) = &cg.guard {
                if !guard_expr_trivially_entailed(
                    guard,
                    &sub_map,
                    enclosing_givens,
                    &enclosing_pred_keys,
                ) {
                    return None;
                }
            }
        }
        for eg in &cdecl.extra_guards {
            if !guard_expr_trivially_entailed(eg, &sub_map, enclosing_givens, &enclosing_pred_keys) {
                return None;
            }
        }
    }

    Some(pairs)
}

pub(crate) fn instantiate_from_claim_goal(
    cdecl: &ClaimDecl,
    enclosing_givens: &[GivenBinding],
    enclosing_preds: &[&Expr],
) -> Option<Expr> {
    let pairs = resolve_from_claim_instantiation(cdecl, enclosing_givens, enclosing_preds)?;
    let mut sub_map: HashMap<String, Expr> = HashMap::new();
    for (cg_name, outer) in &pairs {
        if cg_name != &outer.name {
            sub_map.insert(
                cg_name.clone(),
                Expr {
                    kind: ExprKind::Var(outer.name.clone()),
                    span: cdecl.goal.span,
                },
            );
        }
    }
    if sub_map.is_empty() {
        Some(cdecl.goal.clone())
    } else {
        Some(subst_exprs_in_expr(&cdecl.goal, &sub_map))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum IndGivenRole {
    IndVar,
    OuterShadow(Type),
    UnusedInhabited,
}

pub(crate) fn classify_induction_claim_givens<'a>(
    cdecl: &'a ClaimDecl,
    ind_var: &str,
    enclosing_givens: &[GivenBinding],
) -> Result<(Option<&'a GivenBinding>, Vec<IndGivenRole>), String> {
    let mut roles = Vec::with_capacity(cdecl.givens.len());
    let mut ind_binding: Option<&'a GivenBinding> = None;
    for g in &cdecl.givens {
        if g.guard.is_none() && g.name != ind_var {
            if let Some(outer) = enclosing_givens.iter().rev().find(|og| og.name == g.name) {
                let compatible = g.ty == outer.ty || (g.ty == Type::Int && outer.ty == Type::Nat);
                if !compatible {
                    return Err(format!(
                        "claim `{}` narrows outer parameter `{}` from `{}` to `{}`",
                        cdecl.name,
                        g.name,
                        outer.ty.as_str(),
                        g.ty.as_str()
                    ));
                }
                roles.push(IndGivenRole::OuterShadow(outer.ty));
                continue;
            }
            let used_in_guards = cdecl
                .givens
                .iter()
                .filter_map(|og| og.guard.as_ref())
                .chain(cdecl.extra_guards.iter())
                .any(|e| expr_mentions_var(e, &g.name));
            let used_in_assumes = cdecl
                .assumes
                .iter()
                .any(|a| expr_mentions_var(&a.expr, &g.name));
            let used_in_goal = expr_mentions_var(&cdecl.goal, &g.name);
            if matches!(g.ty, Type::Nat | Type::Int)
                && !used_in_guards
                && !used_in_assumes
                && !used_in_goal
            {
                roles.push(IndGivenRole::UnusedInhabited);
                continue;
            }
        }
        if ind_binding.is_some() {
            return Err(format!(
                "claim `{}` introduces multiple induction/unbound `given` parameters",
                cdecl.name
            ));
        }
        ind_binding = Some(g);
        roles.push(IndGivenRole::IndVar);
    }
    Ok((ind_binding, roles))
}

fn claim_is_unconditionally_citable(
    cdecl: &ClaimDecl,
    enclosing_givens: &[GivenBinding],
    enclosing_preds: &[&Expr],
) -> bool {
    resolve_from_claim_instantiation(cdecl, enclosing_givens, enclosing_preds).is_some()
}

fn verify_witness_obligation(
    wnames: &[(String, Span)],
    goal: &Expr,
    goal_span: Span,
    witnesses: &HashMap<String, &WitnessDecl>,
    witness_env: &BTreeMap<String, Value>,
    defs: &HashMap<String, &DefDecl>,
) -> Result<(), Diagnostic> {
    if wnames.is_empty() {
        return Err(Diagnostic::error(
            "EFM0302",
            "expected at least one witness name in `by witness(...)`",
            goal_span,
            "empty witness list",
        ));
    }
    for (wname, wspan) in wnames {
        if !witnesses.contains_key(wname) {
            let mut diag = Diagnostic::error(
                "EFM0302",
                format!("unknown witness `{}`", wname),
                *wspan,
                "not declared in module",
            );
            if let Some(sug) = best_match(wname, witnesses.keys().map(|s| s.as_str())) {
                diag = diag.with_help(format!("did you mean `{}`?", sug));
            }
            return Err(diag);
        }
    }

    let label = wnames
        .iter()
        .map(|(n, _)| n.as_str())
        .collect::<Vec<_>>()
        .join(", ");

    match eval_expr(goal, witness_env, defs, 0) {
        Ok(Value::Bool(true)) => Ok(()),
        Ok(Value::Bool(false)) => {
            let detail = find_witness_failure_detail(goal, witness_env, defs)
                .unwrap_or_else(|| format!("witness `{}` falsified goal", label));
            let val_preview = wnames
                .iter()
                .filter_map(|(n, _)| witness_env.get(n).map(|v| format!("{} = {}", n, v.display())))
                .collect::<Vec<_>>()
                .join(", ");
            let mut diag = Diagnostic::error(
                "EFM0206",
                format!("witness `{}` failed verification", label),
                goal_span,
                detail,
            );
            if !val_preview.is_empty() {
                diag = diag.with_note(val_preview);
            }
            Err(diag.with_help("repair the constructive witness definition and re-run `efmc`"))
        }
        Ok(other) => Err(Diagnostic::error(
            "EFM0206",
            format!("goal returned non-Bool value `{}`", other.display()),
            goal_span,
            "expected Bool",
        )),
        Err(EvalError::Overflow) => Err(Diagnostic::error(
            "EFM0206",
            "witness evaluation overflowed".to_string(),
            goal_span,
            "overflow",
        )),
        Err(EvalError::Runtime(msg)) => Err(Diagnostic::error(
            "EFM0206",
            format!("witness evaluation error: {}", msg),
            goal_span,
            "runtime error",
        )),
    }
}

#[allow(clippy::too_many_arguments)]
fn subst_scalar_witnesses_expr(
    expr: &Expr,
    bound_vars: &HashSet<String>,
    witness_env: &BTreeMap<String, Value>,
) -> Expr {
    let kind = match &expr.kind {
        ExprKind::IntLit(v) => ExprKind::IntLit(*v),
        ExprKind::BoolLit(b) => ExprKind::BoolLit(*b),
        ExprKind::Var(name) => {
            if !bound_vars.contains(name) {
                match witness_env.get(name) {
                    Some(Value::Int(v)) => {
                        if *v >= 0 {
                            ExprKind::IntLit(*v)
                        } else if let Some(abs_v) = v.checked_neg() {
                            ExprKind::Unary {
                                op: UnaryOp::Neg,
                                expr: Box::new(Expr {
                                    kind: ExprKind::IntLit(abs_v),
                                    span: expr.span,
                                }),
                            }
                        } else {
                            ExprKind::IntLit(*v)
                        }
                    }
                    Some(Value::Bool(b)) => ExprKind::BoolLit(*b),
                    _ => ExprKind::Var(name.clone()),
                }
            } else {
                ExprKind::Var(name.clone())
            }
        }
        ExprKind::ListLit(items) => ExprKind::ListLit(
            items
                .iter()
                .map(|e| subst_scalar_witnesses_expr(e, bound_vars, witness_env))
                .collect(),
        ),
        ExprKind::Unary { op, expr: inner } => ExprKind::Unary {
            op: *op,
            expr: Box::new(subst_scalar_witnesses_expr(inner, bound_vars, witness_env)),
        },
        ExprKind::Binary { op, left, right } => ExprKind::Binary {
            op: *op,
            left: Box::new(subst_scalar_witnesses_expr(left, bound_vars, witness_env)),
            right: Box::new(subst_scalar_witnesses_expr(right, bound_vars, witness_env)),
        },
        ExprKind::Call { name, name_span, args } => ExprKind::Call {
            name: name.clone(),
            name_span: *name_span,
            args: args
                .iter()
                .map(|a| subst_scalar_witnesses_expr(a, bound_vars, witness_env))
                .collect(),
        },
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => ExprKind::If {
            cond: Box::new(subst_scalar_witnesses_expr(cond, bound_vars, witness_env)),
            then_branch: Box::new(subst_scalar_witnesses_expr(
                then_branch,
                bound_vars,
                witness_env,
            )),
            else_branch: Box::new(subst_scalar_witnesses_expr(
                else_branch,
                bound_vars,
                witness_env,
            )),
        },
    };
    Expr {
        kind,
        span: expr.span,
    }
}

fn subst_scalar_witnesses_just(
    just: &Justification,
    bound_vars: &HashSet<String>,
    witness_env: &BTreeMap<String, Value>,
) -> Justification {
    match just {
        Justification::Sos(cert) => {
            Justification::Sos(subst_scalar_witnesses_expr(cert, bound_vars, witness_env))
        }
        Justification::PosMul {
            multiplier,
            mult_claim,
            mult_span,
            zero_claim,
        } => Justification::PosMul {
            multiplier: subst_scalar_witnesses_expr(multiplier, bound_vars, witness_env),
            mult_claim: mult_claim.clone(),
            mult_span: *mult_span,
            zero_claim: zero_claim.clone(),
        },
        other => other.clone(),
    }
}

fn subst_scalar_witnesses_claim(
    claim: &ClaimDecl,
    outer_vars: &HashSet<String>,
    witness_env: &BTreeMap<String, Value>,
) -> ClaimDecl {
    let mut vars = outer_vars.clone();
    for g in &claim.givens {
        vars.insert(g.name.clone());
    }
    let givens = claim
        .givens
        .iter()
        .map(|g| GivenBinding {
            name: g.name.clone(),
            ty: g.ty,
            guard: g
                .guard
                .as_ref()
                .map(|gd| subst_scalar_witnesses_expr(gd, &vars, witness_env)),
            span: g.span,
        })
        .collect();
    let extra_guards = claim
        .extra_guards
        .iter()
        .map(|eg| subst_scalar_witnesses_expr(eg, &vars, witness_env))
        .collect();
    let assumes = claim
        .assumes
        .iter()
        .map(|a| AssumeDecl {
            label: a.label.clone(),
            expr: subst_scalar_witnesses_expr(&a.expr, &vars, witness_env),
            span: a.span,
        })
        .collect();
    let goal = subst_scalar_witnesses_expr(&claim.goal, &vars, witness_env);
    let justification = subst_scalar_witnesses_just(&claim.justification, &vars, witness_env);
    ClaimDecl {
        name: claim.name.clone(),
        name_span: claim.name_span,
        givens,
        extra_guards,
        assumes,
        goal,
        goal_span: claim.goal_span,
        justification,
        just_span: claim.just_span,
    }
}

fn verify_justification(
    just: &Justification,
    just_span: Span,
    goal: &Expr,
    goal_span: Span,
    givens: &[GivenBinding],
    preds: &[&Expr],
    witnesses: &HashMap<String, &WitnessDecl>,
    witness_env: &BTreeMap<String, Value>,
    defs: &HashMap<String, &DefDecl>,
    claim_map: &HashMap<String, (&ClaimDecl, bool)>,
) -> Result<bool, Diagnostic> {
    let has_scalar_witness = witness_env
        .values()
        .any(|v| matches!(v, Value::Int(_) | Value::Bool(_)));
    let sub_just_owned;
    let sub_goal_owned;
    let sub_givens_owned: Vec<GivenBinding>;
    let sub_preds_owned: Vec<Expr>;
    let sub_preds_refs: Vec<&Expr>;
    let sub_claims_owned: HashMap<String, (ClaimDecl, bool)>;
    let sub_claim_map: HashMap<String, (&ClaimDecl, bool)>;

    let (just, goal, givens, preds, claim_map) = if has_scalar_witness
        && !matches!(
            just,
            Justification::Unproven | Justification::Eval | Justification::Witness(..)
        ) {
        let bound_vars: HashSet<String> = givens.iter().map(|g| g.name.clone()).collect();
        sub_just_owned = subst_scalar_witnesses_just(just, &bound_vars, witness_env);
        sub_goal_owned = subst_scalar_witnesses_expr(goal, &bound_vars, witness_env);
        sub_givens_owned = givens
            .iter()
            .map(|g| GivenBinding {
                name: g.name.clone(),
                ty: g.ty,
                guard: g
                    .guard
                    .as_ref()
                    .map(|gd| subst_scalar_witnesses_expr(gd, &bound_vars, witness_env)),
                span: g.span,
            })
            .collect();
        sub_preds_owned = preds
            .iter()
            .map(|p| subst_scalar_witnesses_expr(p, &bound_vars, witness_env))
            .collect();
        sub_preds_refs = sub_preds_owned.iter().collect();
        sub_claims_owned = claim_map
            .iter()
            .map(|(k, &(cdecl, ok))| {
                (
                    k.clone(),
                    (subst_scalar_witnesses_claim(cdecl, &bound_vars, witness_env), ok),
                )
            })
            .collect();
        sub_claim_map = sub_claims_owned
            .iter()
            .map(|(k, (cdecl, ok))| (k.clone(), (cdecl, *ok)))
            .collect();
        (
            &sub_just_owned,
            &sub_goal_owned,
            sub_givens_owned.as_slice(),
            sub_preds_refs.as_slice(),
            &sub_claim_map,
        )
    } else {
        (just, goal, givens, preds, claim_map)
    };
    match just {
        Justification::Unproven => Ok(false),
        Justification::Eval => {
            let mut rel_vars: HashSet<String> = givens
                .iter()
                .filter(|g| expr_mentions_var(goal, &g.name))
                .map(|g| g.name.clone())
                .collect();
            loop {
                let mut changed = false;
                for &p in preds {
                    let mentioned: Vec<&str> = givens
                        .iter()
                        .filter(|g| expr_mentions_var(p, &g.name))
                        .map(|g| g.name.as_str())
                        .collect();
                    if mentioned.iter().any(|v| rel_vars.contains(*v)) {
                        for v in mentioned {
                            if rel_vars.insert(v.to_string()) {
                                changed = true;
                            }
                        }
                    }
                }
                if !changed {
                    break;
                }
            }
            let eval_givens: Vec<GivenBinding> = givens
                .iter()
                .filter(|g| rel_vars.contains(&g.name))
                .cloned()
                .collect();
            let eval_preds: Vec<&Expr> = preds
                .iter()
                .copied()
                .filter(|p| {
                    givens
                        .iter()
                        .all(|g| rel_vars.contains(&g.name) || !expr_mentions_var(p, &g.name))
                })
                .collect();

            let envs = infer_finite_domain(&eval_givens, &eval_preds, 10_000).ok_or_else(|| {
                Diagnostic::error(
                    "EFM0207",
                    "`by eval` requires a finite bounded domain (<= 10,000 points)".to_string(),
                    just_span,
                    "unbounded domain cannot be exhaustively decided",
                )
                .with_help("add an upper bound (`where n <= 50`) or use `by ring` / `by linear` / `by induction(...)`")
            })?;
            for env in envs {
                let mut full_env = witness_env.clone();
                for (k, v) in env {
                    full_env.insert(k, v);
                }
                let mut ok = true;
                for &p in &eval_preds {
                    if !matches!(eval_expr(p, &full_env, defs, 0), Ok(Value::Bool(true))) {
                        ok = false;
                        break;
                    }
                }
                if !ok {
                    continue;
                }
                match eval_expr(goal, &full_env, defs, 0) {
                    Ok(Value::Bool(true)) => {}
                    Ok(Value::Bool(false)) => {
                        let detail = find_witness_failure_detail(goal, &full_env, defs)
                            .unwrap_or_else(|| "evaluated to false".to_string());
                        return Err(Diagnostic::error(
                            "EFM0101",
                            "`by eval` failed on finite domain".to_string(),
                            goal_span,
                            detail,
                        ));
                    }
                    Err(e) => {
                        return Err(Diagnostic::error(
                            "EFM0207",
                            format!("`by eval` runtime error: {:?}", e),
                            goal_span,
                            "evaluation error",
                        ));
                    }
                    Ok(_) => {
                        return Err(Diagnostic::error(
                            "EFM0207",
                            "`by eval` goal did not evaluate to Bool".to_string(),
                            goal_span,
                            "type error",
                        ));
                    }
                }
            }
            Ok(true)
        }
        Justification::Linear => {
            check_linear(goal, goal_span, givens, preds, defs)?;
            Ok(true)
        }
        Justification::Ring => {
            check_ring(goal, goal_span, givens, preds, defs)?;
            Ok(true)
        }
        Justification::Sos(cert) => {
            if let ExprKind::Var(cname) = &cert.kind {
                let is_var_or_witness =
                    givens.iter().any(|g| g.name == *cname) || witnesses.contains_key(cname);
                if !is_var_or_witness {
                    if let Some(&(_, ok)) = claim_map.get(cname) {
                        if !ok {
                            return Err(Diagnostic::error(
                                "EFM0209",
                                format!(
                                    "referenced claim `{}` in `by sos({})` failed earlier verification",
                                    cname, cname
                                ),
                                cert.span,
                                "failed claim dependency",
                            )
                            .with_help(format!(
                                "fix the earlier failure in claim `{}` and use `conclude by {}` (or `by from({})`) instead of `by sos({})`",
                                cname, cname, cname, cname
                            )));
                        }
                        return verify_justification(
                            &Justification::From(vec![(cname.clone(), cert.span)]),
                            just_span,
                            goal,
                            goal_span,
                            givens,
                            preds,
                            witnesses,
                            witness_env,
                            defs,
                            claim_map,
                        );
                    }
                }
            }
            check_sos(cert, goal, goal_span, givens, preds, defs)?;
            Ok(true)
        }
        Justification::PosMul {
            multiplier,
            mult_claim,
            mult_span,
            zero_claim,
        } => {
            let (goal_lhs, goal_rhs) = match &goal.kind {
                ExprKind::Binary {
                    op: BinaryOp::Ge,
                    left,
                    right,
                } => (left, right),
                ExprKind::Binary {
                    op: BinaryOp::Le,
                    left,
                    right,
                } => (right, left),
                _ => {
                    return Err(Diagnostic::error(
                        "EFM0209",
                        "`by pos_mul(...)` requires a `>=` or `<=` inequality goal".to_string(),
                        goal_span,
                        "not a weak inequality",
                    ));
                }
            };

            let nonneg_vars = collect_nonneg_vars(givens, preds);
            if let Err((span, msg, help)) =
                check_cone_nonneg(multiplier, &nonneg_vars, givens, preds, defs)
            {
                return Err(
                    Diagnostic::error("EFM0206", msg, span, "multiplier cone violation")
                        .with_help(help),
                );
            }
            let m_poly = expr_to_poly(multiplier).map_err(|msg| {
                Diagnostic::error("EFM0205", msg, multiplier.span, "not a polynomial")
            })?;
            if m_poly.is_empty() {
                return Err(Diagnostic::error(
                    "EFM0206",
                    "`by pos_mul` multiplier cannot be the zero polynomial".to_string(),
                    multiplier.span,
                    "identically zero multiplier",
                ));
            }

            let mult_decl = match claim_map.get(mult_claim) {
                Some(&(cdecl, true)) => cdecl,
                Some(&(_, false)) => {
                    return Err(Diagnostic::error(
                        "EFM0209",
                        format!(
                            "referenced multiplier claim `{}` failed earlier verification",
                            mult_claim
                        ),
                        *mult_span,
                        "failed dependency",
                    ));
                }
                None => {
                    let mut diag = Diagnostic::error(
                        "EFM0302",
                        format!("unknown claim `{}` in `by pos_mul(...)`", mult_claim),
                        *mult_span,
                        "claim not found",
                    );
                    if let Some(sug) = best_match(mult_claim, claim_map.keys().map(|s| s.as_str())) {
                        diag = diag.with_help(format!("did you mean `{}`?", sug));
                    }
                    return Err(diag);
                }
            };
            if !mult_decl.givens.is_empty()
                || !mult_decl.extra_guards.is_empty()
                || !mult_decl.assumes.is_empty()
            {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "multiplier claim `{}` has local hypotheses and cannot be cancelled unconditionally",
                        mult_claim
                    ),
                    *mult_span,
                    "guarded multiplier claim",
                ));
            }
            let (mult_lhs, mult_rhs) = match &mult_decl.goal.kind {
                ExprKind::Binary {
                    op: BinaryOp::Ge | BinaryOp::Gt,
                    left,
                    right,
                } => (left, right),
                ExprKind::Binary {
                    op: BinaryOp::Le | BinaryOp::Lt,
                    left,
                    right,
                } => (right, left),
                _ => {
                    return Err(Diagnostic::error(
                        "EFM0209",
                        format!(
                            "multiplier claim `{}` must prove an inequality",
                            mult_claim
                        ),
                        mult_decl.goal_span,
                        "not an inequality",
                    ));
                }
            };

            let goal_gap = poly_sub(
                &expr_to_poly(goal_lhs).map_err(|msg| {
                    Diagnostic::error("EFM0205", msg, goal_lhs.span, "not a polynomial")
                })?,
                &expr_to_poly(goal_rhs).map_err(|msg| {
                    Diagnostic::error("EFM0205", msg, goal_rhs.span, "not a polynomial")
                })?,
            )
            .map_err(|msg| Diagnostic::error("EFM0205", msg, goal_span, "overflow"))?;
            let mult_gap = poly_sub(
                &expr_to_poly(mult_lhs).map_err(|msg| {
                    Diagnostic::error("EFM0205", msg, mult_lhs.span, "not a polynomial")
                })?,
                &expr_to_poly(mult_rhs).map_err(|msg| {
                    Diagnostic::error("EFM0205", msg, mult_rhs.span, "not a polynomial")
                })?,
            )
            .map_err(|msg| Diagnostic::error("EFM0205", msg, mult_decl.goal_span, "overflow"))?;
            let expected_mult = poly_mul(&m_poly, &goal_gap)
                .map_err(|msg| Diagnostic::error("EFM0205", msg, multiplier.span, "overflow"))?;
            let raw_residual = poly_sub(&mult_gap, &expected_mult)
                .map_err(|msg| Diagnostic::error("EFM0205", msg, *mult_span, "overflow"))?;
            let mut eqs = collect_equality_polys(preds);
            eqs.extend(collect_implied_zero_eqs(givens, preds));
            let residual = reduce_poly_modulo(raw_residual, &eqs, true);
            if !residual.is_empty() {
                let res_str = format_poly(&residual);
                return Err(Diagnostic::error(
                    "EFM0205",
                    format!(
                        "multiplier claim `{}` does not match `M * (LHS - RHS)`",
                        mult_claim
                    ),
                    *mult_span,
                    format!("mismatch residual: {}", res_str),
                )
                .with_note(format!("mult_gap - M * goal_gap = {}", res_str))
                .with_help(
                    "ensure the multiplier `M` matches `mult_claim` exactly up to polynomial identity",
                ));
            }

            if let Some((zero_claim, zero_span)) = zero_claim {
                let zero_decl = match claim_map.get(zero_claim) {
                    Some(&(cdecl, true)) => cdecl,
                    Some(&(_, false)) => {
                        return Err(Diagnostic::error(
                            "EFM0209",
                            format!(
                                "referenced zero-locus claim `{}` failed earlier verification",
                                zero_claim
                            ),
                            *zero_span,
                            "failed dependency",
                        ));
                    }
                    None => {
                        let mut diag = Diagnostic::error(
                            "EFM0302",
                            format!("unknown claim `{}` in `by pos_mul(...)`", zero_claim),
                            *zero_span,
                            "claim not found",
                        );
                        if let Some(sug) = best_match(zero_claim, claim_map.keys().map(|s| s.as_str()))
                        {
                            diag = diag.with_help(format!("did you mean `{}`?", sug));
                        }
                        return Err(diag);
                    }
                };
                if !zero_decl.givens.is_empty() || !zero_decl.assumes.is_empty() {
                    return Err(Diagnostic::error(
                        "EFM0209",
                        format!(
                            "zero-locus claim `{}` cannot introduce extra `given` or `assume` bindings",
                            zero_claim
                        ),
                        *zero_span,
                        "unsupported hypothesis form",
                    )
                    .with_help("use `when <expr> == 0 [and ...]` on the zero-locus claim"));
                }
                let goal_canon = goal.canonical_text();
                if zero_decl.goal.canonical_text() != goal_canon {
                    return Err(Diagnostic::error(
                        "EFM0209",
                        format!(
                            "zero-locus claim `{}` proves `{}` instead of `{}`",
                            zero_claim,
                            zero_decl.goal.canonical_text(),
                            goal_canon
                        ),
                        zero_decl.goal_span,
                        "zero-locus goal mismatch",
                    ));
                }

                if !zero_decl.extra_guards.is_empty() {
                    let zero_exprs = extract_zero_conjuncts(&zero_decl.extra_guards).ok_or_else(|| {
                        Diagnostic::error(
                            "EFM0209",
                            format!(
                                "zero-locus claim `{}` guards must be a conjunction of `expr == 0` checks",
                                zero_claim
                            ),
                            *zero_span,
                            "invalid zero-locus guard",
                        )
                        .with_help("use `when <expr> == 0 [and ...]` on the zero-locus claim")
                    })?;
                    for ze in zero_exprs {
                        if !cone_guaranteed_pos(multiplier, ze, &nonneg_vars, givens, preds, defs) {
                            return Err(Diagnostic::error(
                                "EFM0206",
                                format!(
                                    "`{} != 0` does not guarantee multiplier `{}` is strictly positive",
                                    ze.canonical_text(),
                                    multiplier.canonical_text()
                                ),
                                ze.span,
                                "multiplier may still vanish",
                            )
                            .with_help(
                                "strengthen `zero_claim` so every vanishing factor of `M` is explicitly guarded as `== 0`",
                            ));
                        }
                    }
                }
            } else {
                let one_expr = Expr {
                    kind: ExprKind::IntLit(1),
                    span: multiplier.span,
                };
                if !cone_guaranteed_pos(multiplier, &one_expr, &nonneg_vars, givens, preds, defs) {
                    return Err(Diagnostic::error(
                        "EFM0206",
                        format!(
                            "single-claim `by pos_mul` multiplier `{}` is not guaranteed strictly positive (`> 0`)",
                            multiplier.canonical_text()
                        ),
                        multiplier.span,
                        "multiplier may vanish",
                    )
                    .with_help(
                        "either use a strictly positive multiplier (e.g. `1 + x^2` or a `> 0` variable) or add a `when ... == 0` zero-locus claim",
                    ));
                }
            }

            Ok(true)
        }
        Justification::Witness(wnames) => {
            verify_witness_obligation(wnames, goal, goal_span, witnesses, witness_env, defs)?;
            Ok(true)
        }
        Justification::From(refs) => {
            let mut inst_goals: Vec<Expr> = Vec::new();
            for (cname, cspan) in refs {
                match claim_map.get(cname) {
                    Some(&(cdecl, true)) => {
                        let Some(inst_goal) = instantiate_from_claim_goal(cdecl, givens, preds) else {
                            return Err(Diagnostic::error(
                                "EFM0209",
                                format!(
                                    "claim `{}` has local hypotheses and cannot be cited unconditionally in `by from(...)`",
                                    cname
                                ),
                                *cspan,
                                "guarded or parameterized claim",
                            )
                            .with_help(
                                "use `by cases(...)` for guarded branches or `by pos_mul(...)` for multiplier zero-locus claims",
                            ));
                        };
                        inst_goals.push(inst_goal);
                    }
                    Some(&(_, false)) => {
                        return Err(Diagnostic::error(
                            "EFM0209",
                            format!("referenced claim `{}` failed earlier verification", cname),
                            *cspan,
                            "failed dependency",
                        ));
                    }
                    None => {
                        let mut diag = Diagnostic::error(
                            "EFM0302",
                            format!("unknown claim `{}` in `by from(...)`", cname),
                            *cspan,
                            "claim not found",
                        );
                        if let Some(sug) = best_match(cname, claim_map.keys().map(|s| s.as_str())) {
                            diag = diag.with_help(format!("did you mean `{}`?", sug));
                        }
                        return Err(diag);
                    }
                }
            }
            let mut local_preds: Vec<&Expr> = preds.to_vec();
            let mut claim_goals: Vec<&Expr> = Vec::with_capacity(inst_goals.len());
            for ig in &inst_goals {
                local_preds.push(ig);
                claim_goals.push(ig);
            }

            let mut conjuncts = Vec::new();
            split_conjunctions(goal, &mut conjuncts);
            let claim_texts: Vec<String> = claim_goals.iter().map(|g| g.canonical_text()).collect();

            for conj in conjuncts {
                let c_text = conj.canonical_text();
                if claim_texts.iter().any(|t| *t == c_text) {
                    continue;
                }
                if check_ring(conj, conj.span, givens, &local_preds, defs).is_ok() {
                    continue;
                }
                if check_linear(conj, conj.span, givens, &local_preds, defs).is_ok() {
                    continue;
                }
                if find_from_poly_combination(conj, &claim_goals, givens, &local_preds).is_some() {
                    continue;
                }
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "`by from(...)` could not derive conjunct `{}` from cited claims",
                        c_text
                    ),
                    conj.span,
                    "unproved conjunct",
                )
                .with_help("cite an additional `claim` or prove this conjunct directly"));
            }
            Ok(true)
        }
        Justification::Cases(refs) => {
            if refs.is_empty() {
                return Err(Diagnostic::error(
                    "EFM0209",
                    "`by cases(...)` requires at least one case claim".to_string(),
                    just_span,
                    "empty case list",
                ));
            }
            let goal_canon = goal.canonical_text();
            let mut branch_guards: Vec<Vec<&Expr>> = Vec::with_capacity(refs.len());
            for (cname, cspan) in refs {
                match claim_map.get(cname) {
                    Some(&(cdecl, true)) => {
                        if cdecl.goal.canonical_text() != goal_canon {
                            return Err(Diagnostic::error(
                                "EFM0209",
                                format!(
                                    "case claim `{}` proves `{}` instead of theorem goal `{}`",
                                    cname,
                                    cdecl.goal.canonical_text(),
                                    goal_canon
                                ),
                                cdecl.goal_span,
                                "case goal mismatch",
                            ));
                        }
                        if !cdecl.givens.is_empty() || !cdecl.assumes.is_empty() {
                            return Err(Diagnostic::error(
                                "EFM0209",
                                format!(
                                    "case claim `{}` cannot introduce local `given` or `assume` bindings",
                                    cname
                                ),
                                *cspan,
                                "unsupported case hypothesis",
                            )
                            .with_help(
                                "use `when <cond>` on case claims instead of local `given` or `assume` bindings",
                            ));
                        }
                        branch_guards.push(cdecl.extra_guards.iter().collect());
                    }
                    Some(&(_, false)) => {
                        return Err(Diagnostic::error(
                            "EFM0209",
                            format!("case claim `{}` failed earlier verification", cname),
                            *cspan,
                            "failed case",
                        ));
                    }
                    None => {
                        let mut diag = Diagnostic::error(
                            "EFM0302",
                            format!("unknown case claim `{}`", cname),
                            *cspan,
                            "claim not found",
                        );
                        if let Some(sug) = best_match(cname, claim_map.keys().map(|s| s.as_str())) {
                            diag = diag.with_help(format!("did you mean `{}`?", sug));
                        }
                        return Err(diag);
                    }
                }
            }

            // Exhaustiveness check: every valid assignment must match >=1 branch (conjunction of its `when` guards).
            if !branch_guards.iter().any(|bg| bg.is_empty()) {
                if let Some(envs) = infer_finite_domain(givens, preds, 2_000) {
                    for env in envs {
                        let mut full_env = witness_env.clone();
                        for (k, v) in &env {
                            full_env.insert(k.clone(), v.clone());
                        }
                        let valid = preds.iter().all(|p| {
                            matches!(eval_expr(p, &full_env, defs, 0), Ok(Value::Bool(true)))
                        });
                        if !valid {
                            continue;
                        }
                        let covered = branch_guards.iter().any(|bg| {
                            bg.iter().all(|g| {
                                matches!(eval_expr(g, &full_env, defs, 0), Ok(Value::Bool(true)))
                            })
                        });
                        if !covered {
                            let assign: Vec<String> = env
                                .iter()
                                .map(|(k, v)| format!("{} = {}", k, v.display()))
                                .collect();
                            return Err(Diagnostic::error(
                                "EFM0209",
                                "`by cases(...)` does not cover all valid inputs".to_string(),
                                just_span,
                                format!("uncovered case at {}", assign.join(", ")),
                            ));
                        }
                    }
                } else if !check_cases_exhaustive_unbounded(givens, preds, &branch_guards) {
                    return Err(Diagnostic::error(
                        "EFM0209",
                        "`by cases(...)` guards are not provably exhaustive over the unbounded domain".to_string(),
                        just_span,
                        "non-exhaustive case split",
                    )
                    .with_help(
                        "ensure the `when` guards partition all valid inputs (e.g., all 6 orderings of `(a, b, c)`)",
                    ));
                }
            }
            Ok(true)
        }
        Justification::WlogOrder {
            vars,
            ordered_claim,
            claim_span,
        } => verify_wlog_order(
            vars,
            ordered_claim,
            *claim_span,
            just_span,
            goal,
            goal_span,
            givens,
            preds,
            defs,
            claim_map,
        ),
        Justification::Induction {
            var,
            var_span,
            base,
            base_span,
            step,
            step_span,
        } => {
            let var_is_nat = givens
                .iter()
                .any(|g| g.name == *var && matches!(g.ty, Type::Nat));
            if !var_is_nat {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "`by induction` variable `{}` must be a `given {}: Nat` parameter",
                        var, var
                    ),
                    *var_span,
                    "not a `Nat` parameter",
                ));
            }
            let (base_decl, base_ok) = match claim_map.get(base) {
                Some(&(c, ok)) => (c, ok),
                None => {
                    let mut diag = Diagnostic::error(
                        "EFM0302",
                        format!("unknown base claim `{}` in `by induction`", base),
                        *base_span,
                        "claim not found",
                    );
                    if let Some(sug) = best_match(base, claim_map.keys().map(|s| s.as_str())) {
                        diag = diag.with_help(format!("did you mean `{}`?", sug));
                    }
                    return Err(diag);
                }
            };
            if !base_ok {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!("base claim `{}` failed verification", base),
                    *base_span,
                    "failed base case",
                ));
            }

            let (step_decl, step_ok) = match claim_map.get(step) {
                Some(&(c, ok)) => (c, ok),
                None => {
                    let mut diag = Diagnostic::error(
                        "EFM0302",
                        format!("unknown step claim `{}` in `by induction`", step),
                        *step_span,
                        "claim not found",
                    );
                    if let Some(sug) = best_match(step, claim_map.keys().map(|s| s.as_str())) {
                        diag = diag.with_help(format!("did you mean `{}`?", sug));
                    }
                    return Err(diag);
                }
            };
            if !step_ok {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!("inductive step claim `{}` failed verification", step),
                    *step_span,
                    "failed inductive step",
                ));
            }

            // Structural + algebraic check on base claim:
            // Supports closed `show P(0)`, `where var == 0 show P(var)`, or `given m: Nat where m == 0 show P(m)`,
            // plus harmless unguarded re-declarations of outer params or unused Nat/Int givens.
            let (base_ind_var, _) = match classify_induction_claim_givens(base_decl, var, givens) {
                Ok(res) => res,
                Err(msg) => {
                    return Err(Diagnostic::error(
                        "EFM0209",
                        format!("base claim `{}` has invalid `given` signature: {}", base, msg),
                        base_decl.name_span,
                        "too many or incompatible `given` parameters",
                    ));
                }
            };
            if let Some(bg) = base_ind_var {
                if !matches!(bg.ty, Type::Nat) {
                    return Err(Diagnostic::error(
                        "EFM0209",
                        format!(
                            "base claim `{}` parameter `{}` must have type `Nat`",
                            base, bg.name
                        ),
                        bg.span,
                        "expected `Nat`",
                    ));
                }
            }
            let base_var = base_ind_var
                .map(|g| g.name.as_str())
                .unwrap_or(var.as_str());

            let has_zero_guard = base_decl
                .givens
                .iter()
                .filter_map(|g| g.guard.as_ref())
                .chain(base_decl.extra_guards.iter())
                .chain(base_decl.assumes.iter().map(|a| &a.expr))
                .any(|e| expr_contains_zero_guard(e, base_var));

            if base_ind_var.is_some() && !has_zero_guard {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "base claim `{}` introducing `{}` must guard it with `where {} == 0`",
                        base, base_var, base_var
                    ),
                    base_decl.name_span,
                    "missing `== 0` base guard",
                ));
            }

            let zero_expr = Expr {
                kind: ExprKind::IntLit(0),
                span: *base_span,
            };
            let goal_at_zero = subst_var(goal, var, &zero_expr);
            let base_at_zero = if has_zero_guard {
                subst_var(&base_decl.goal, base_var, &zero_expr)
            } else {
                base_decl.goal.clone()
            };

            if !goals_algebraically_eq(&base_at_zero, &goal_at_zero) {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "base claim `{}` does not match `{}` at `{} = 0`",
                        base, var, var
                    ),
                    base_decl.goal_span,
                    "base case mismatch",
                ));
            }

            let base_outer_givens: Vec<GivenBinding> = givens
                .iter()
                .filter(|g| g.name != *var)
                .cloned()
                .collect();
            let base_outer_preds: Vec<&Expr> = preds
                .iter()
                .copied()
                .filter(|p| !expr_mentions_var(p, var))
                .collect();
            for a in &base_decl.assumes {
                let a_at_zero = if has_zero_guard {
                    subst_var(&a.expr, base_var, &zero_expr)
                } else {
                    a.expr.clone()
                };
                if check_ring(&a_at_zero, a.span, &base_outer_givens, &base_outer_preds, defs)
                    .is_err()
                    && check_linear(
                        &a_at_zero,
                        a.span,
                        &base_outer_givens,
                        &base_outer_preds,
                        defs,
                    )
                    .is_err()
                {
                    return Err(Diagnostic::error(
                        "EFM0209",
                        format!(
                            "unverified assumption `{}` in base claim `{}`",
                            a.label, base
                        ),
                        a.span,
                        "assumption in base claim could not be derived from definitions",
                    ));
                }
            }

            // Structural + algebraic check on step claim:
            // Supports BOTH mathematically equivalent forms:
            //   Form A (forward):  `given k: Nat; assume ih: P(k); show P(k + 1)`
            //   Form B (backward): `[given n: Nat] where/when n >= 1 (or n > 0 / n != 0); assume ih: P(n - 1); show P(n)`
            // Plus harmless unguarded re-declarations of outer params or unused Nat/Int givens.
            let step_ind_var = match classify_induction_claim_givens(step_decl, var, givens) {
                Ok((iv, _)) => {
                    if iv.map(|g| !matches!(g.ty, Type::Nat)).unwrap_or(false) {
                        return Err(Diagnostic::error(
                            "EFM0209",
                            format!(
                                "step claim `{}` must introduce at most one `Nat` parameter (`given k: Nat` or `when {} >= 1`)",
                                step, var
                            ),
                            step_decl.name_span,
                            "invalid inductive step signature",
                        ));
                    }
                    iv
                }
                Err(_) => {
                    return Err(Diagnostic::error(
                        "EFM0209",
                        format!(
                            "step claim `{}` must introduce at most one `Nat` parameter (`given k: Nat` or `when {} >= 1`)",
                            step, var
                        ),
                        step_decl.name_span,
                        "invalid inductive step signature",
                    ));
                }
            };
            let step_var = step_ind_var
                .map(|g| g.name.as_str())
                .unwrap_or(var.as_str());
            let step_guards: Vec<&Expr> = step_decl
                .givens
                .iter()
                .filter_map(|g| g.guard.as_ref())
                .chain(step_decl.extra_guards.iter())
                .collect();
            let is_backward_step = if step_guards.is_empty() {
                false
            } else if step_guards
                .iter()
                .all(|g| expr_is_positive_nat_guard(g, step_var))
            {
                true
            } else {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "step claim `{}` guards must be empty (for `{} -> {} + 1`) or strictly `{} >= 1` / `{} > 0` (for `{} - 1 -> {}`)",
                        step, step_var, step_var, step_var, step_var, step_var, step_var
                    ),
                    step_decl.name_span,
                    "invalid inductive step signature",
                ));
            };

            let step_var_expr = Expr {
                kind: ExprKind::Var(step_var.to_string()),
                span: *step_span,
            };
            let one_expr = Expr {
                kind: ExprKind::IntLit(1),
                span: *step_span,
            };
            let (expected_ih, expected_step_goal) = if is_backward_step {
                let pred_expr = Expr {
                    kind: ExprKind::Binary {
                        op: BinaryOp::Sub,
                        left: Box::new(step_var_expr.clone()),
                        right: Box::new(one_expr),
                    },
                    span: *step_span,
                };
                (
                    subst_var(goal, var, &pred_expr),
                    subst_var(goal, var, &step_var_expr),
                )
            } else {
                let succ_expr = Expr {
                    kind: ExprKind::Binary {
                        op: BinaryOp::Add,
                        left: Box::new(step_var_expr.clone()),
                        right: Box::new(one_expr),
                    },
                    span: *step_span,
                };
                (
                    subst_var(goal, var, &step_var_expr),
                    subst_var(goal, var, &succ_expr),
                )
            };
            let ih_idx = step_decl
                .assumes
                .iter()
                .position(|a| goals_algebraically_eq(&a.expr, &expected_ih));

            if !goals_algebraically_eq(&step_decl.goal, &expected_step_goal) || ih_idx.is_none() {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "step claim `{}` must assume `{}` and prove `{}`",
                        step,
                        expected_ih.canonical_text(),
                        expected_step_goal.canonical_text(),
                    ),
                    step_decl.goal_span,
                    "inductive step shape mismatch",
                ));
            }

            let ih_pos = ih_idx.unwrap();
            let mut step_givens: Vec<GivenBinding> = givens
                .iter()
                .filter(|g| g.name != step_var)
                .cloned()
                .collect();
            if step_decl.givens.is_empty() {
                if let Some(outer_v) = givens.iter().find(|g| g.name == *var) {
                    step_givens.push(outer_v.clone());
                }
            } else {
                step_givens.extend(step_decl.givens.iter().cloned());
            }
            let mut step_preds: Vec<&Expr> = preds
                .iter()
                .copied()
                .filter(|p| !expr_mentions_var(p, step_var))
                .collect();
            for g in &step_guards {
                step_preds.push(g);
            }
            step_preds.push(&expected_ih);
            for (idx, a) in step_decl.assumes.iter().enumerate() {
                if idx == ih_pos {
                    continue;
                }
                if check_ring(&a.expr, a.span, &step_givens, &step_preds, defs).is_err()
                    && check_linear(&a.expr, a.span, &step_givens, &step_preds, defs).is_err()
                {
                    return Err(Diagnostic::error(
                        "EFM0209",
                        format!(
                            "unverified assumption `{}` in inductive step `{}`",
                            a.label, step
                        ),
                        a.span,
                        "step assumption could not be derived from definitions and inductive hypothesis",
                    ));
                }
                step_preds.push(&a.expr);
            }

            Ok(true)
        }
    }
}

fn ineq_sides(expr: &Expr) -> Option<(&Expr, &Expr, bool)> {
    match &expr.kind {
        ExprKind::Binary {
            op: BinaryOp::Ge,
            left,
            right,
        } => Some((left, right, false)),
        ExprKind::Binary {
            op: BinaryOp::Le,
            left,
            right,
        } => Some((right, left, false)),
        ExprKind::Binary {
            op: BinaryOp::Gt,
            left,
            right,
        } => Some((left, right, true)),
        ExprKind::Binary {
            op: BinaryOp::Lt,
            left,
            right,
        } => Some((right, left, true)),
        _ => None,
    }
}

fn ineq_gap_poly(lhs: &Expr, rhs: &Expr, strict: bool) -> Result<crate::algebra::Poly, Diagnostic> {
    let lp = expr_to_poly(lhs)
        .map_err(|msg| Diagnostic::error("EFM0205", msg, lhs.span, "not a polynomial"))?;
    let rp = expr_to_poly(rhs)
        .map_err(|msg| Diagnostic::error("EFM0205", msg, rhs.span, "not a polynomial"))?;
    let mut gap = poly_sub(&lp, &rp)
        .map_err(|msg| Diagnostic::error("EFM0205", msg, lhs.span, "polynomial overflow"))?;
    if strict {
        let entry = gap.entry(BTreeMap::new()).or_insert(0);
        *entry -= 1;
        if *entry == 0 {
            gap.remove(&BTreeMap::new());
        }
    }
    Ok(gap)
}

#[allow(clippy::too_many_arguments)]
fn verify_wlog_order(
    vars: &[(String, Span)],
    ordered_claim: &str,
    claim_span: Span,
    just_span: Span,
    goal: &Expr,
    goal_span: Span,
    givens: &[GivenBinding],
    preds: &[&Expr],
    defs: &HashMap<String, &DefDecl>,
    claim_map: &HashMap<String, (&ClaimDecl, bool)>,
) -> Result<bool, Diagnostic> {
    if vars.len() < 2 {
        return Err(Diagnostic::error(
            "EFM0209",
            "`by wlog_order(...)` requires at least two ordered variables",
            just_span,
            "too few ordered variables",
        ));
    }

    let Some((goal_lhs, goal_rhs, goal_strict)) = ineq_sides(goal) else {
        return Err(Diagnostic::error(
            "EFM0209",
            "`by wlog_order(...)` requires an inequality goal (`>=`, `<=`, `>`, or `<`)",
            goal_span,
            "not an inequality goal",
        ));
    };

    let mut seen_vars = HashSet::new();
    let mut var_ty: Option<Type> = None;
    let given_map: HashMap<&str, Type> = givens.iter().map(|g| (g.name.as_str(), g.ty)).collect();

    for (vname, vspan) in vars {
        if !seen_vars.insert(vname.as_str()) {
            return Err(Diagnostic::error(
                "EFM0209",
                format!("duplicate variable `{}` in `by wlog_order(...)`", vname),
                *vspan,
                "duplicate ordered variable",
            ));
        }
        let Some(&ty) = given_map.get(vname.as_str()) else {
            let mut diag = Diagnostic::error(
                "EFM0302",
                format!("unknown variable `{}` in `by wlog_order(...)`", vname),
                *vspan,
                "variable not in scope",
            );
            if let Some(sug) = best_match(vname, givens.iter().map(|g| g.name.as_str())) {
                diag = diag.with_help(format!("did you mean `{}`?", sug));
            }
            return Err(diag);
        };
        if !ty.is_numeric() {
            return Err(Diagnostic::error(
                "EFM0209",
                format!(
                    "variable `{}` in `by wlog_order(...)` must have type `Nat` or `Int`, found `{}`",
                    vname,
                    ty.as_str()
                ),
                *vspan,
                "non-numeric WLOG variable",
            ));
        }
        match var_ty {
            None => var_ty = Some(ty),
            Some(prev) if prev != ty => {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "all variables in `by wlog_order(...)` must share the same numeric type (expected `{}`, found `{}` on `{}`)",
                        prev.as_str(),
                        ty.as_str(),
                        vname
                    ),
                    *vspan,
                    "variable type mismatch",
                ));
            }
            Some(_) => {}
        }
    }

    for p in preds {
        if let Some((vname, _)) = vars.iter().find(|(v, _)| expr_mentions_var(p, v)) {
            return Err(Diagnostic::error(
                "EFM0209",
                format!(
                    "outer hypothesis `{}` constrains ordered variable `{}` in `by wlog_order(...)`",
                    p.canonical_text(),
                    vname
                ),
                just_span,
                "constrained WLOG variable",
            )
            .with_help(
                "apply `by wlog_order(...)` in a context without `where`/`when`/`assume` constraints on the permuted variables",
            ));
        }
    }

    let base_gap = ineq_gap_poly(goal_lhs, goal_rhs, goal_strict)?;
    for pair in vars.windows(2) {
        let a = &pair[0].0;
        let b = &pair[1].0;
        let sw_lhs = swap_vars_in_expr(goal_lhs, a, b);
        let sw_rhs = swap_vars_in_expr(goal_rhs, a, b);
        let sw_gap = ineq_gap_poly(&sw_lhs, &sw_rhs, goal_strict)?;
        let diff = poly_sub(&sw_gap, &base_gap).map_err(|msg| {
            Diagnostic::error("EFM0205", msg, just_span, "polynomial overflow")
        })?;
        if !diff.is_empty() {
            return Err(Diagnostic::error(
                "EFM0209",
                format!(
                    "goal is not symmetric under swapping `{}` and `{}` in `by wlog_order(...)`",
                    a, b
                ),
                just_span,
                format!("asymmetric residual: {}", format_poly(&diff)),
            )
            .with_help(
                "ensure the goal's algebraic gap `LHS - RHS` is invariant under every permutation of the ordered variables",
            ));
        }
    }

    let ord_decl = match claim_map.get(ordered_claim) {
        Some(&(cdecl, true)) => cdecl,
        Some(&(_, false)) => {
            return Err(Diagnostic::error(
                "EFM0209",
                format!(
                    "ordered claim `{}` failed earlier verification",
                    ordered_claim
                ),
                claim_span,
                "failed ordered claim",
            ));
        }
        None => {
            let mut diag = Diagnostic::error(
                "EFM0302",
                format!(
                    "unknown ordered claim `{}` in `by wlog_order(...)`",
                    ordered_claim
                ),
                claim_span,
                "claim not found",
            );
            if let Some(sug) = best_match(ordered_claim, claim_map.keys().map(|s| s.as_str())) {
                diag = diag.with_help(format!("did you mean `{}`?", sug));
            }
            return Err(diag);
        }
    };

    let Some((ord_lhs, ord_rhs, ord_strict)) = ineq_sides(&ord_decl.goal) else {
        return Err(Diagnostic::error(
            "EFM0209",
            format!(
                "ordered claim `{}` must prove an inequality (`>=`, `<=`, `>`, or `<`)",
                ordered_claim
            ),
            ord_decl.goal_span,
            "not an inequality claim",
        ));
    };

    let k = vars.len();
    if ord_decl.givens.len() == k - 1
        && ord_decl.extra_guards.is_empty()
        && ord_decl.assumes.is_empty()
    {
        // Form 2: Weyl-chamber nonnegative slack parameters g_1 .. g_{k-1} + smallest var v_k.
        let mut slack_map = HashMap::new();
        for (j, g) in ord_decl.givens.iter().enumerate() {
            if !matches!(g.ty, Type::Nat) || g.guard.is_some() {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "Weyl-chamber slack parameter `{}` in ordered claim `{}` must be an unguarded `Nat`",
                        g.name, ordered_claim
                    ),
                    g.span,
                    "expected unguarded `Nat` slack parameter",
                ));
            }
            if seen_vars.contains(g.name.as_str()) {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "slack parameter `{}` in `{}` cannot shadow an ordered variable",
                        g.name, ordered_claim
                    ),
                    g.span,
                    "slack variable shadows ordered variable",
                ));
            }
            let diff_expr = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Sub,
                    left: Box::new(Expr {
                        kind: ExprKind::Var(vars[j].0.clone()),
                        span: vars[j].1,
                    }),
                    right: Box::new(Expr {
                        kind: ExprKind::Var(vars[j + 1].0.clone()),
                        span: vars[j + 1].1,
                    }),
                },
                span: g.span,
            };
            slack_map.insert(g.name.clone(), diff_expr);
        }

        for (vname, _) in &vars[..k - 1] {
            if expr_mentions_var(&ord_decl.goal, vname) {
                return Err(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "slack-form ordered claim `{}` cannot directly reference outer variable `{}`",
                        ordered_claim, vname
                    ),
                    ord_decl.goal_span,
                    "unsubstituted outer variable",
                )
                .with_help(format!(
                    "rewrite `{}` in terms of the slack parameters and `{}`",
                    vname,
                    vars[k - 1].0
                )));
            }
        }

        let sub_lhs = subst_exprs_in_expr(ord_lhs, &slack_map);
        let sub_rhs = subst_exprs_in_expr(ord_rhs, &slack_map);
        let sub_gap = ineq_gap_poly(&sub_lhs, &sub_rhs, ord_strict)?;
        let res = poly_sub(&sub_gap, &base_gap)
            .map_err(|msg| Diagnostic::error("EFM0205", msg, claim_span, "polynomial overflow"))?;
        if !res.is_empty() {
            return Err(Diagnostic::error(
                "EFM0209",
                format!(
                    "slack substitution in `{}` does not equal the goal gap",
                    ordered_claim
                ),
                claim_span,
                format!("mismatch residual: {}", format_poly(&res)),
            ));
        }
        Ok(true)
    } else if ord_decl.givens.is_empty()
        || (ord_decl.givens.len() == k
            && ord_decl.givens.iter().all(|g| match var_ty {
                Some(expected_ty) => {
                    g.ty == expected_ty || (expected_ty == Type::Nat && g.ty == Type::Int)
                }
                None => g.ty.is_numeric(),
            }))
    {
        // Form 1: Ordered or unconditional claim over `vars` (directly or with `k` compatible alpha-renamed `given` params).
        let mut alpha_map: HashMap<String, Expr> = HashMap::new();
        if ord_decl.givens.len() == k {
            for (g, (vname, vspan)) in ord_decl.givens.iter().zip(vars.iter()) {
                alpha_map.insert(
                    g.name.clone(),
                    Expr {
                        kind: ExprKind::Var(vname.clone()),
                        span: *vspan,
                    },
                );
            }
        }
        let sub_ord_lhs = if alpha_map.is_empty() {
            ord_lhs.clone()
        } else {
            subst_exprs_in_expr(ord_lhs, &alpha_map)
        };
        let sub_ord_rhs = if alpha_map.is_empty() {
            ord_rhs.clone()
        } else {
            subst_exprs_in_expr(ord_rhs, &alpha_map)
        };
        let ord_gap = ineq_gap_poly(&sub_ord_lhs, &sub_ord_rhs, ord_strict)?;
        let res = poly_sub(&ord_gap, &base_gap)
            .map_err(|msg| Diagnostic::error("EFM0205", msg, claim_span, "polynomial overflow"))?;
        if !res.is_empty() {
            return Err(Diagnostic::error(
                "EFM0209",
                format!(
                    "ordered claim `{}` goal does not match the WLOG target inequality",
                    ordered_claim
                ),
                ord_decl.goal_span,
                format!("mismatch residual: {}", format_poly(&res)),
            ));
        }

        let order_exprs: Vec<Expr> = vars
            .windows(2)
            .map(|pair| Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Ge,
                    left: Box::new(Expr {
                        kind: ExprKind::Var(pair[0].0.clone()),
                        span: pair[0].1,
                    }),
                    right: Box::new(Expr {
                        kind: ExprKind::Var(pair[1].0.clone()),
                        span: pair[1].1,
                    }),
                },
                span: just_span,
            })
            .collect();
        let mut ordered_preds: Vec<&Expr> = preds.to_vec();
        ordered_preds.extend(order_exprs.iter());

        let renamed_hyps: Vec<Expr> = ord_decl
            .givens
            .iter()
            .filter_map(|g| g.guard.as_ref())
            .chain(ord_decl.extra_guards.iter())
            .chain(ord_decl.assumes.iter().map(|a| &a.expr))
            .map(|h| {
                if alpha_map.is_empty() {
                    h.clone()
                } else {
                    subst_exprs_in_expr(h, &alpha_map)
                }
            })
            .collect();

        for hyp in &renamed_hyps {
            let mut parts = Vec::new();
            split_conjunctions(hyp, &mut parts);
            for part in parts {
                if check_linear(part, part.span, givens, &ordered_preds, defs).is_err() {
                    let chain: Vec<&str> = vars.iter().map(|(v, _)| v.as_str()).collect();
                    return Err(Diagnostic::error(
                        "EFM0209",
                        format!(
                            "ordered claim hypothesis `{}` is not entailed by `{}`",
                            part.canonical_text(),
                            chain.join(" >= ")
                        ),
                        part.span,
                        "unentailed ordered claim hypothesis",
                    )
                    .with_help(
                        "weaken the `when`/`assume` guards on `ordered_claim` to follow from adjacent `>=` ordering",
                    ));
                }
            }
        }
        Ok(true)
    } else {
        Err(Diagnostic::error(
            "EFM0209",
            format!(
                "ordered claim `{}` does not match guarded form or `{}`-parameter Weyl slack form",
                ordered_claim,
                k - 1
            ),
            claim_span,
            "invalid ordered claim signature",
        )
        .with_help(format!(
            "use either a guarded claim with `when {} >= ...` or {} unguarded `Nat` slack `given` parameters",
            vars[0].0,
            k - 1
        )))
    }
}

fn typecheck_bool_expr(
    expr: &Expr,
    role: &str,
    vars: &BTreeMap<String, Type>,
    defs: &HashMap<String, &DefDecl>,
    witnesses: &HashMap<String, &WitnessDecl>,
) -> Result<(), Diagnostic> {
    let ty = typecheck_expr(expr, vars, defs, witnesses)?;
    if ty != Type::Bool {
        return Err(Diagnostic::error(
            "EFM0002",
            format!("{} must have type `Bool`, found `{}`", role, ty.as_str()),
            expr.span,
            "expected `Bool`",
        ));
    }
    Ok(())
}

/// Blind syntax, type, and proof-shape linter.
///
/// Guarantees zero math/residual leakage: never runs Pass 1 counterexample or vacuity probing,
/// never evaluates witnesses, and never checks polynomial/linear/symmetry/exhaustiveness math.
pub fn lint_module(module: &Module) -> LintReport {
    let mut defs: HashMap<String, &DefDecl> = HashMap::new();
    let mut witnesses: HashMap<String, &WitnessDecl> = HashMap::new();
    let mut diagnostics: Vec<Diagnostic> = Vec::new();

    for item in &module.items {
        match item {
            Item::Def(d) => {
                defs.insert(d.name.clone(), d);
            }
            Item::Witness(w) => {
                witnesses.insert(w.name.clone(), w);
            }
            Item::Theorem(_) => {}
        }
    }

    // Typecheck defs
    for item in &module.items {
        if let Item::Def(d) = item {
            let mut vars = BTreeMap::new();
            for (pn, pt, _) in &d.params {
                vars.insert(pn.clone(), *pt);
            }
            match typecheck_expr(&d.body, &vars, &defs, &witnesses) {
                Ok(actual) => {
                    if !types_compatible(d.ret_ty, actual) {
                        diagnostics.push(Diagnostic::error(
                            "EFM0002",
                            format!(
                                "def `{}` declared return type `{}` but body has type `{}`",
                                d.name,
                                d.ret_ty.as_str(),
                                actual.as_str()
                            ),
                            d.body.span,
                            "return type mismatch",
                        ));
                    }
                }
                Err(diag) => diagnostics.push(diag),
            }
        }
    }

    // Typecheck witnesses only (do NOT evaluate witness values)
    for item in &module.items {
        if let Item::Witness(w) = item {
            let empty = BTreeMap::new();
            match typecheck_expr(&w.value, &empty, &defs, &witnesses) {
                Ok(actual) => {
                    if !types_compatible(w.ty, actual) {
                        diagnostics.push(Diagnostic::error(
                            "EFM0002",
                            format!(
                                "witness `{}` declared type `{}` but value has type `{}`",
                                w.name,
                                w.ty.as_str(),
                                actual.as_str()
                            ),
                            w.value.span,
                            "witness type mismatch",
                        ));
                    }
                }
                Err(diag) => diagnostics.push(diag),
            }
        }
    }

    let mut total_obligations = 0usize;
    let mut unproven_stubs = 0usize;

    for item in &module.items {
        let thm = match item {
            Item::Theorem(t) => t,
            _ => continue,
        };

        let mut thm_vars = BTreeMap::new();
        for g in &thm.givens {
            thm_vars.insert(g.name.clone(), g.ty);
            if let Some(guard) = &g.guard {
                if let Err(d) = typecheck_bool_expr(guard, "guard", &thm_vars, &defs, &witnesses) {
                    diagnostics.push(d);
                }
            }
        }
        for eg in &thm.extra_guards {
            if let Err(d) = typecheck_bool_expr(eg, "guard", &thm_vars, &defs, &witnesses) {
                diagnostics.push(d);
            }
        }
        for a in &thm.assumes {
            if let Err(d) = typecheck_bool_expr(&a.expr, "assumption", &thm_vars, &defs, &witnesses)
            {
                diagnostics.push(d);
            }
        }
        let thm_goal_type_ok = match typecheck_bool_expr(
            &thm.goal,
            "theorem goal",
            &thm_vars,
            &defs,
            &witnesses,
        ) {
            Ok(()) => true,
            Err(d) => {
                diagnostics.push(d);
                false
            }
        };

        let mut claim_map: HashMap<String, &ClaimDecl> = HashMap::new();

        for claim in &thm.claims {
            total_obligations += 1;
            if matches!(claim.justification, Justification::Unproven) {
                unproven_stubs += 1;
            }
            let mut claim_vars = thm_vars.clone();

            for g in &claim.givens {
                claim_vars.insert(g.name.clone(), g.ty);
                if let Some(guard) = &g.guard {
                    if let Err(d) =
                        typecheck_bool_expr(guard, "guard", &claim_vars, &defs, &witnesses)
                    {
                        diagnostics.push(d);
                    }
                }
            }
            for eg in &claim.extra_guards {
                if let Err(d) = typecheck_bool_expr(eg, "guard", &claim_vars, &defs, &witnesses) {
                    diagnostics.push(d);
                }
            }
            for a in &claim.assumes {
                if let Err(d) =
                    typecheck_bool_expr(&a.expr, "assumption", &claim_vars, &defs, &witnesses)
                {
                    diagnostics.push(d);
                }
            }
            let goal_type_ok = match typecheck_bool_expr(
                &claim.goal,
                "claim goal",
                &claim_vars,
                &defs,
                &witnesses,
            ) {
                Ok(()) => true,
                Err(d) => {
                    diagnostics.push(d);
                    false
                }
            };
            let known_claims: HashSet<&str> = claim_map.keys().map(|s| s.as_str()).collect();
            typecheck_justification(
                &claim.justification,
                &claim_vars,
                &defs,
                &witnesses,
                &known_claims,
                &mut diagnostics,
            );

            let (active_givens, active_preds) = build_active_scope(
                &thm.givens,
                &thm.extra_guards,
                &thm.assumes,
                &claim.givens,
                &claim.extra_guards,
                &claim.assumes,
            );

            lint_justification_shape(
                &claim.justification,
                claim.just_span,
                &claim.goal,
                claim.goal_span,
                goal_type_ok,
                &active_givens,
                &active_preds,
                &witnesses,
                &claim_map,
                &mut diagnostics,
            );

            claim_map.insert(claim.name.clone(), claim);
        }

        total_obligations += 1;
        if matches!(thm.conclude, Justification::Unproven) {
            unproven_stubs += 1;
        }
        let known_claims: HashSet<&str> = claim_map.keys().map(|s| s.as_str()).collect();
        typecheck_justification(
            &thm.conclude,
            &thm_vars,
            &defs,
            &witnesses,
            &known_claims,
            &mut diagnostics,
        );
        let (thm_givens, thm_preds) = build_active_scope(
            &[],
            &[],
            &[],
            &thm.givens,
            &thm.extra_guards,
            &thm.assumes,
        );
        lint_justification_shape(
            &thm.conclude,
            thm.conclude_span,
            &thm.goal,
            thm.goal_span,
            thm_goal_type_ok,
            &thm_givens,
            &thm_preds,
            &witnesses,
            &claim_map,
            &mut diagnostics,
        );
    }

    let errors = diagnostics
        .iter()
        .filter(|d| matches!(d.severity, crate::span::Severity::Error))
        .count();
    let status = if errors == 0 {
        LintStatus::Valid
    } else {
        LintStatus::Invalid
    };

    LintReport {
        module_name: module.name.clone(),
        status,
        total_obligations,
        unproven_stubs,
        diagnostics,
    }
}

#[allow(clippy::too_many_arguments)]
fn lint_justification_shape(
    just: &Justification,
    just_span: Span,
    goal: &Expr,
    goal_span: Span,
    goal_type_ok: bool,
    givens: &[GivenBinding],
    preds: &[&Expr],
    witnesses: &HashMap<String, &WitnessDecl>,
    claim_map: &HashMap<String, &ClaimDecl>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    match just {
        Justification::Unproven | Justification::Eval => {}
        Justification::Sos(cert) => {
            if let ExprKind::Var(cname) = &cert.kind {
                let is_var_or_witness =
                    givens.iter().any(|g| g.name == *cname) || witnesses.contains_key(cname);
                if !is_var_or_witness && claim_map.contains_key(cname) {
                    let from_just = Justification::From(vec![(cname.clone(), cert.span)]);
                    lint_justification_shape(
                        &from_just,
                        just_span,
                        goal,
                        goal_span,
                        goal_type_ok,
                        givens,
                        preds,
                        witnesses,
                        claim_map,
                        diagnostics,
                    );
                    return;
                }
            }
            if goal_type_ok && ineq_sides(goal).is_none() {
                diagnostics.push(Diagnostic::error(
                    "EFM0209",
                    "`by sos(...)` requires an inequality goal (`>=`, `<=`, `>`, or `<`)"
                        .to_string(),
                    goal_span,
                    "not an inequality",
                ));
            }
        }
        Justification::Ring => {
            if goal_type_ok
                && !matches!(
                    &goal.kind,
                    ExprKind::Binary {
                        op: BinaryOp::Eq,
                        ..
                    }
                )
            {
                diagnostics.push(
                    Diagnostic::error(
                        "EFM0209",
                        "`by ring` requires an equality goal (`LHS == RHS`)".to_string(),
                        goal_span,
                        "not an equality",
                    )
                    .with_help(
                        "for polynomial inequalities, use `by sos(<certificate>)` instead",
                    ),
                );
            }
        }
        Justification::Linear => {
            if goal_type_ok
                && !matches!(
                    &goal.kind,
                    ExprKind::Binary {
                        op: BinaryOp::Eq
                            | BinaryOp::Le
                            | BinaryOp::Ge
                            | BinaryOp::Lt
                            | BinaryOp::Gt,
                        ..
                    }
                )
            {
                diagnostics.push(Diagnostic::error(
                    "EFM0209",
                    "`by linear` requires an arithmetic comparison (`==`, `<=`, `>=`, `<`, `>`)"
                        .to_string(),
                    goal_span,
                    "not an arithmetic comparison",
                ));
            }
        }
        Justification::Witness(wnames) => {
            for (wname, wspan) in wnames {
                if !witnesses.contains_key(wname) {
                    let mut diag = Diagnostic::error(
                        "EFM0302",
                        format!("unknown witness `{}`", wname),
                        *wspan,
                        "not declared in module",
                    );
                    if let Some(sug) = best_match(wname, witnesses.keys().map(|s| s.as_str())) {
                        diag = diag.with_help(format!("did you mean `{}`?", sug));
                    }
                    diagnostics.push(diag);
                }
            }
        }
        Justification::PosMul {
            mult_claim,
            mult_span,
            zero_claim,
            ..
        } => {
            if goal_type_ok
                && !matches!(
                    &goal.kind,
                    ExprKind::Binary {
                        op: BinaryOp::Ge | BinaryOp::Le,
                        ..
                    }
                )
            {
                diagnostics.push(Diagnostic::error(
                    "EFM0209",
                    "`by pos_mul(...)` requires a `>=` or `<=` inequality goal".to_string(),
                    goal_span,
                    "not a weak inequality",
                ));
            }

            match claim_map.get(mult_claim) {
                Some(&mult_decl) => {
                    if !mult_decl.givens.is_empty()
                        || !mult_decl.extra_guards.is_empty()
                        || !mult_decl.assumes.is_empty()
                    {
                        diagnostics.push(Diagnostic::error(
                            "EFM0209",
                            format!(
                                "multiplier claim `{}` has local hypotheses and cannot be cancelled unconditionally",
                                mult_claim
                            ),
                            *mult_span,
                            "guarded multiplier claim",
                        ));
                    }
                    if ineq_sides(&mult_decl.goal).is_none() {
                        diagnostics.push(Diagnostic::error(
                            "EFM0209",
                            format!(
                                "multiplier claim `{}` must prove an inequality",
                                mult_claim
                            ),
                            mult_decl.goal_span,
                            "not an inequality",
                        ));
                    }
                }
                None => {
                    let mut diag = Diagnostic::error(
                        "EFM0302",
                        format!("unknown claim `{}` in `by pos_mul(...)`", mult_claim),
                        *mult_span,
                        "claim not found",
                    );
                    if let Some(sug) = best_match(mult_claim, claim_map.keys().map(|s| s.as_str()))
                    {
                        diag = diag.with_help(format!("did you mean `{}`?", sug));
                    }
                    diagnostics.push(diag);
                }
            }

            if let Some((zero_claim, zero_span)) = zero_claim {
                match claim_map.get(zero_claim) {
                    Some(&zero_decl) => {
                        if !zero_decl.givens.is_empty() || !zero_decl.assumes.is_empty() {
                            diagnostics.push(
                                Diagnostic::error(
                                    "EFM0209",
                                    format!(
                                        "zero-locus claim `{}` cannot introduce extra `given` or `assume` bindings",
                                        zero_claim
                                    ),
                                    *zero_span,
                                    "unsupported hypothesis form",
                                )
                                .with_help("use `when <expr> == 0 [and ...]` on the zero-locus claim"),
                            );
                        }
                        let goal_canon = goal.canonical_text();
                        if zero_decl.goal.canonical_text() != goal_canon {
                            diagnostics.push(Diagnostic::error(
                                "EFM0209",
                                format!(
                                    "zero-locus claim `{}` proves `{}` instead of `{}`",
                                    zero_claim,
                                    zero_decl.goal.canonical_text(),
                                    goal_canon
                                ),
                                zero_decl.goal_span,
                                "zero-locus goal mismatch",
                            ));
                        }
                        if !zero_decl.extra_guards.is_empty()
                            && extract_zero_conjuncts(&zero_decl.extra_guards).is_none()
                        {
                            diagnostics.push(
                                Diagnostic::error(
                                    "EFM0209",
                                    format!(
                                        "zero-locus claim `{}` guards must be a conjunction of `expr == 0` checks",
                                        zero_claim
                                    ),
                                    *zero_span,
                                    "invalid zero-locus guard",
                                )
                                .with_help("use `when <expr> == 0 [and ...]` on the zero-locus claim"),
                            );
                        }
                    }
                    None => {
                        let mut diag = Diagnostic::error(
                            "EFM0302",
                            format!("unknown claim `{}` in `by pos_mul(...)`", zero_claim),
                            *zero_span,
                            "claim not found",
                        );
                        if let Some(sug) = best_match(zero_claim, claim_map.keys().map(|s| s.as_str()))
                        {
                            diag = diag.with_help(format!("did you mean `{}`?", sug));
                        }
                        diagnostics.push(diag);
                    }
                }
            }
        }
        Justification::From(refs) => {
            if refs.is_empty() {
                diagnostics.push(Diagnostic::error(
                    "EFM0209",
                    "`by from(...)` requires at least one claim reference".to_string(),
                    just_span,
                    "empty reference list",
                ));
                return;
            }
            for (cname, cspan) in refs {
                match claim_map.get(cname) {
                    Some(&cdecl) => {
                        if !claim_is_unconditionally_citable(cdecl, givens, preds) {
                            diagnostics.push(
                                Diagnostic::error(
                                    "EFM0209",
                                    format!(
                                        "claim `{}` has local hypotheses and cannot be cited unconditionally in `by from(...)`",
                                        cname
                                    ),
                                    *cspan,
                                    "guarded or parameterized claim",
                                )
                                .with_help(
                                    "use `by cases(...)` for guarded branches or `by pos_mul(...)` for multiplier zero-locus claims",
                                ),
                            );
                        }
                    }
                    None => {
                        let mut diag = Diagnostic::error(
                            "EFM0302",
                            format!("unknown claim `{}` in `by from(...)`", cname),
                            *cspan,
                            "claim not found",
                        );
                        if let Some(sug) = best_match(cname, claim_map.keys().map(|s| s.as_str())) {
                            diag = diag.with_help(format!("did you mean `{}`?", sug));
                        }
                        diagnostics.push(diag);
                    }
                }
            }
        }
        Justification::Cases(refs) => {
            if refs.is_empty() {
                diagnostics.push(Diagnostic::error(
                    "EFM0209",
                    "`by cases(...)` requires at least one case claim".to_string(),
                    just_span,
                    "empty case list",
                ));
                return;
            }
            let goal_canon = goal.canonical_text();
            for (cname, cspan) in refs {
                match claim_map.get(cname) {
                    Some(&cdecl) => {
                        if cdecl.goal.canonical_text() != goal_canon {
                            diagnostics.push(Diagnostic::error(
                                "EFM0209",
                                format!(
                                    "case claim `{}` proves `{}` instead of theorem goal `{}`",
                                    cname,
                                    cdecl.goal.canonical_text(),
                                    goal_canon
                                ),
                                cdecl.goal_span,
                                "case goal mismatch",
                            ));
                        }
                        if !cdecl.givens.is_empty() || !cdecl.assumes.is_empty() {
                            diagnostics.push(
                                Diagnostic::error(
                                    "EFM0209",
                                    format!(
                                        "case claim `{}` cannot introduce local `given` or `assume` bindings",
                                        cname
                                    ),
                                    *cspan,
                                    "unsupported case hypothesis",
                                )
                                .with_help(
                                    "use `when <cond>` on case claims instead of local `given` or `assume` bindings",
                                ),
                            );
                        }
                    }
                    None => {
                        let mut diag = Diagnostic::error(
                            "EFM0302",
                            format!("unknown case claim `{}`", cname),
                            *cspan,
                            "claim not found",
                        );
                        if let Some(sug) = best_match(cname, claim_map.keys().map(|s| s.as_str())) {
                            diag = diag.with_help(format!("did you mean `{}`?", sug));
                        }
                        diagnostics.push(diag);
                    }
                }
            }
        }
        Justification::WlogOrder {
            vars,
            ordered_claim,
            claim_span,
        } => {
            if vars.len() < 2 {
                diagnostics.push(Diagnostic::error(
                    "EFM0209",
                    "`by wlog_order(...)` requires at least two ordered variables",
                    just_span,
                    "too few ordered variables",
                ));
                return;
            }
            if goal_type_ok && ineq_sides(goal).is_none() {
                diagnostics.push(Diagnostic::error(
                    "EFM0209",
                    "`by wlog_order(...)` requires an inequality goal (`>=`, `<=`, `>`, or `<`)",
                    goal_span,
                    "not an inequality goal",
                ));
            }

            let mut seen_vars = HashSet::new();
            let mut var_ty: Option<Type> = None;
            let given_map: HashMap<&str, Type> =
                givens.iter().map(|g| (g.name.as_str(), g.ty)).collect();

            for (vname, vspan) in vars {
                if !seen_vars.insert(vname.as_str()) {
                    diagnostics.push(Diagnostic::error(
                        "EFM0209",
                        format!("duplicate variable `{}` in `by wlog_order(...)`", vname),
                        *vspan,
                        "duplicate ordered variable",
                    ));
                    continue;
                }
                let Some(&ty) = given_map.get(vname.as_str()) else {
                    let mut diag = Diagnostic::error(
                        "EFM0302",
                        format!("unknown variable `{}` in `by wlog_order(...)`", vname),
                        *vspan,
                        "variable not in scope",
                    );
                    if let Some(sug) = best_match(vname, givens.iter().map(|g| g.name.as_str())) {
                        diag = diag.with_help(format!("did you mean `{}`?", sug));
                    }
                    diagnostics.push(diag);
                    continue;
                };
                if !ty.is_numeric() {
                    diagnostics.push(Diagnostic::error(
                        "EFM0209",
                        format!(
                            "variable `{}` in `by wlog_order(...)` must have type `Nat` or `Int`, found `{}`",
                            vname,
                            ty.as_str()
                        ),
                        *vspan,
                        "non-numeric WLOG variable",
                    ));
                    continue;
                }
                match var_ty {
                    None => var_ty = Some(ty),
                    Some(prev) if prev != ty => {
                        diagnostics.push(Diagnostic::error(
                            "EFM0209",
                            format!(
                                "all variables in `by wlog_order(...)` must share the same numeric type (expected `{}`, found `{}` on `{}`)",
                                prev.as_str(),
                                ty.as_str(),
                                vname
                            ),
                            *vspan,
                            "variable type mismatch",
                        ));
                    }
                    Some(_) => {}
                }
            }

            for p in preds {
                if let Some((vname, _)) = vars.iter().find(|(v, _)| expr_mentions_var(p, v)) {
                    diagnostics.push(
                        Diagnostic::error(
                            "EFM0209",
                            format!(
                                "outer hypothesis `{}` constrains ordered variable `{}` in `by wlog_order(...)`",
                                p.canonical_text(),
                                vname
                            ),
                            just_span,
                            "constrained WLOG variable",
                        )
                        .with_help(
                            "apply `by wlog_order(...)` in a context without `where`/`when`/`assume` constraints on the permuted variables",
                        ),
                    );
                }
            }

            let Some(&ord_decl) = claim_map.get(ordered_claim) else {
                let mut diag = Diagnostic::error(
                    "EFM0302",
                    format!(
                        "unknown ordered claim `{}` in `by wlog_order(...)`",
                        ordered_claim
                    ),
                    *claim_span,
                    "claim not found",
                );
                if let Some(sug) = best_match(ordered_claim, claim_map.keys().map(|s| s.as_str())) {
                    diag = diag.with_help(format!("did you mean `{}`?", sug));
                }
                diagnostics.push(diag);
                return;
            };

            if ineq_sides(&ord_decl.goal).is_none() {
                diagnostics.push(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "ordered claim `{}` must prove an inequality (`>=`, `<=`, `>`, or `<`)",
                        ordered_claim
                    ),
                    ord_decl.goal_span,
                    "not an inequality claim",
                ));
            }

            let k = vars.len();
            if ord_decl.givens.len() == k - 1
                && ord_decl.extra_guards.is_empty()
                && ord_decl.assumes.is_empty()
            {
                for g in &ord_decl.givens {
                    if !matches!(g.ty, Type::Nat) || g.guard.is_some() {
                        diagnostics.push(Diagnostic::error(
                            "EFM0209",
                            format!(
                                "Weyl-chamber slack parameter `{}` in ordered claim `{}` must be an unguarded `Nat`",
                                g.name, ordered_claim
                            ),
                            g.span,
                            "expected unguarded `Nat` slack parameter",
                        ));
                    }
                    if seen_vars.contains(g.name.as_str()) {
                        diagnostics.push(Diagnostic::error(
                            "EFM0209",
                            format!(
                                "slack parameter `{}` in `{}` cannot shadow an ordered variable",
                                g.name, ordered_claim
                            ),
                            g.span,
                            "slack variable shadows ordered variable",
                        ));
                    }
                }
                for (vname, _) in &vars[..k - 1] {
                    if expr_mentions_var(&ord_decl.goal, vname) {
                        diagnostics.push(
                            Diagnostic::error(
                                "EFM0209",
                                format!(
                                    "slack-form ordered claim `{}` cannot directly reference outer variable `{}`",
                                    ordered_claim, vname
                                ),
                                ord_decl.goal_span,
                                "unsubstituted outer variable",
                            )
                            .with_help(format!(
                                "rewrite `{}` in terms of the slack parameters and `{}`",
                                vname,
                                vars[k - 1].0
                            )),
                        );
                    }
                }
            } else if ord_decl.givens.is_empty()
                || (ord_decl.givens.len() == k
                    && ord_decl.givens.iter().all(|g| match var_ty {
                        Some(expected_ty) => {
                            g.ty == expected_ty || (expected_ty == Type::Nat && g.ty == Type::Int)
                        }
                        None => g.ty.is_numeric(),
                    }))
            {
                // Form 1 structural shape is valid (guarded, unconditional, or alpha-renamed k-parameter form); guard entailment is checked at final grade.
            } else {
                diagnostics.push(
                    Diagnostic::error(
                        "EFM0209",
                        format!(
                            "ordered claim `{}` does not match guarded form or `{}`-parameter Weyl slack form",
                            ordered_claim,
                            k - 1
                        ),
                        *claim_span,
                        "invalid ordered claim signature",
                    )
                    .with_help(format!(
                        "use either a guarded claim with `when {} >= ...` or {} unguarded `Nat` slack `given` parameters",
                        vars[0].0,
                        k - 1
                    )),
                );
            }
        }
        Justification::Induction {
            var,
            var_span,
            base,
            base_span,
            step,
            step_span,
        } => {
            let var_is_nat = givens
                .iter()
                .any(|g| g.name == *var && matches!(g.ty, Type::Nat));
            if !var_is_nat {
                diagnostics.push(Diagnostic::error(
                    "EFM0209",
                    format!(
                        "`by induction` variable `{}` must be a `given {}: Nat` parameter",
                        var, var
                    ),
                    *var_span,
                    "not a `Nat` parameter",
                ));
            }

            match claim_map.get(base) {
                Some(&base_decl) => match classify_induction_claim_givens(base_decl, var, givens) {
                    Err(msg) => {
                        diagnostics.push(Diagnostic::error(
                            "EFM0209",
                            format!("base claim `{}` has invalid `given` signature: {}", base, msg),
                            base_decl.name_span,
                            "too many or incompatible `given` parameters",
                        ));
                    }
                    Ok((Some(bg), _)) => {
                        if !matches!(bg.ty, Type::Nat) {
                            diagnostics.push(Diagnostic::error(
                                "EFM0209",
                                format!(
                                    "base claim `{}` parameter `{}` must have type `Nat`",
                                    base, bg.name
                                ),
                                bg.span,
                                "expected `Nat`",
                            ));
                        }
                        let has_zero_guard = bg
                            .guard
                            .iter()
                            .chain(base_decl.extra_guards.iter())
                            .chain(base_decl.assumes.iter().map(|a| &a.expr))
                            .any(|e| expr_contains_zero_guard(e, &bg.name));
                        if !has_zero_guard {
                            diagnostics.push(Diagnostic::error(
                                "EFM0209",
                                format!(
                                    "base claim `{}` introducing `{}` must guard it with `where {} == 0`",
                                    base, bg.name, bg.name
                                ),
                                base_decl.name_span,
                                "missing `== 0` base guard",
                            ));
                        }
                    }
                    Ok((None, _)) => {}
                },
                None => {
                    let mut diag = Diagnostic::error(
                        "EFM0302",
                        format!("unknown base claim `{}` in `by induction`", base),
                        *base_span,
                        "claim not found",
                    );
                    if let Some(sug) = best_match(base, claim_map.keys().map(|s| s.as_str())) {
                        diag = diag.with_help(format!("did you mean `{}`?", sug));
                    }
                    diagnostics.push(diag);
                }
            }

            match claim_map.get(step) {
                Some(&step_decl) => {
                    let classified = classify_induction_claim_givens(step_decl, var, givens);
                    let step_var = classified
                        .as_ref()
                        .ok()
                        .and_then(|(iv, _)| *iv)
                        .map(|g| g.name.as_str())
                        .unwrap_or(var.as_str());
                    let step_guards: Vec<&Expr> = step_decl
                        .givens
                        .iter()
                        .filter_map(|g| g.guard.as_ref())
                        .chain(step_decl.extra_guards.iter())
                        .collect();
                    let valid_sig = matches!(
                        classified,
                        Ok((iv, _)) if iv.map(|g| matches!(g.ty, Type::Nat)).unwrap_or(true)
                    ) && (step_guards.is_empty()
                        || step_guards
                            .iter()
                            .all(|g| expr_is_positive_nat_guard(g, step_var)));
                    if !valid_sig {
                        diagnostics.push(Diagnostic::error(
                            "EFM0209",
                            format!(
                                "step claim `{}` must introduce at most one `Nat` parameter (unguarded for `k -> k + 1`, or guarded strictly by `{} >= 1` / `{} > 0` for `n - 1 -> n`)",
                                step, step_var, step_var
                            ),
                            step_decl.name_span,
                            "invalid inductive step signature",
                        ));
                    }
                    if step_decl.assumes.is_empty() {
                        diagnostics.push(Diagnostic::error(
                            "EFM0209",
                            format!(
                                "step claim `{}` must include at least one `assume` inductive hypothesis",
                                step
                            ),
                            step_decl.name_span,
                            "missing inductive hypothesis",
                        ));
                    }
                }
                None => {
                    let mut diag = Diagnostic::error(
                        "EFM0302",
                        format!("unknown step claim `{}` in `by induction`", step),
                        *step_span,
                        "claim not found",
                    );
                    if let Some(sug) = best_match(step, claim_map.keys().map(|s| s.as_str())) {
                        diag = diag.with_help(format!("did you mean `{}`?", sug));
                    }
                    diagnostics.push(diag);
                }
            }
        }
    }
}
