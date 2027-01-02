use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::algebra::{
    check_cone_nonneg, collect_implied_zero_vars, collect_nonneg_vars, cone_guaranteed_pos,
    decompose_mul_factors, eval_const_int, expr_is_syntactically_linear, extract_zero_conjuncts,
    find_from_poly_combination, goals_algebraically_eq, is_linearly_nonneg,
    linear_dominates_nonneg, linear_needs_omega_in_lean, polys_up_to_sign_eq, rename_vars_in_expr,
    subst_exprs_in_expr,
};
use crate::ast::*;
use crate::span::Span;

fn emit_type(ty: Type) -> &'static str {
    match ty {
        Type::Nat => "Nat",
        Type::Int => "Int",
        Type::Bool => "Bool",
        Type::ListInt => "List Int",
    }
}

#[derive(Clone)]
struct TypeCtx<'a> {
    vars: BTreeMap<String, Type>,
    defs: &'a HashMap<String, &'a DefDecl>,
    witnesses: &'a HashMap<String, &'a WitnessDecl>,
    simp_safe_defs: &'a HashSet<String>,
}

impl<'a> TypeCtx<'a> {
    fn infer_type(&self, expr: &Expr) -> Type {
        match &expr.kind {
            ExprKind::IntLit(v) => {
                if *v >= 0 {
                    Type::Nat
                } else {
                    Type::Int
                }
            }
            ExprKind::BoolLit(_) => Type::Bool,
            ExprKind::Var(name) => self
                .vars
                .get(name)
                .copied()
                .or_else(|| self.witnesses.get(name).map(|w| w.ty))
                .unwrap_or(Type::Int),
            ExprKind::ListLit(_) => Type::ListInt,
            ExprKind::Unary { op, .. } => match op {
                UnaryOp::Neg => Type::Int,
                UnaryOp::Not => Type::Bool,
            },
            ExprKind::Binary { op, left, right } => match op {
                BinaryOp::Eq
                | BinaryOp::Ne
                | BinaryOp::Lt
                | BinaryOp::Le
                | BinaryOp::Gt
                | BinaryOp::Ge
                | BinaryOp::And
                | BinaryOp::Or
                | BinaryOp::Implies => Type::Bool,
                BinaryOp::Add | BinaryOp::Mul | BinaryOp::Pow => {
                    if self.infer_type(left) == Type::Nat && self.infer_type(right) == Type::Nat {
                        Type::Nat
                    } else {
                        Type::Int
                    }
                }
                BinaryOp::Sub | BinaryOp::Div | BinaryOp::Mod => Type::Int,
            },
            ExprKind::Call { name, .. } => match name.as_str() {
                "len" => Type::Nat,
                "sum_list" | "min_elem" | "max_elem" | "nth" | "dot_list" => Type::Int,
                "mul_list" | "scale_list" => Type::ListInt,
                "in_range"
                | "all_le_list"
                | "is_strictly_increasing"
                | "is_sidon"
                | "is_sum_free" => Type::Bool,
                other => self
                    .defs
                    .get(other)
                    .map(|d| d.ret_ty)
                    .unwrap_or(Type::Int),
            },
            ExprKind::If {
                then_branch,
                else_branch,
                ..
            } => {
                let tt = self.infer_type(then_branch);
                let et = self.infer_type(else_branch);
                if tt == et {
                    tt
                } else if tt.is_numeric() && et.is_numeric() {
                    Type::Int
                } else {
                    tt
                }
            }
        }
    }
}

fn emit_nat_expr(expr: &Expr, ctx: &TypeCtx) -> String {
    match &expr.kind {
        ExprKind::IntLit(v) => {
            if *v < 0 {
                "0".to_string()
            } else {
                v.to_string()
            }
        }
        ExprKind::Var(name) => name.clone(),
        ExprKind::Binary { op, left, right } => {
            let l = emit_nat_expr(left, ctx);
            let r = emit_nat_expr(right, ctx);
            let sym = match op {
                BinaryOp::Add => "+",
                BinaryOp::Sub => "-",
                BinaryOp::Mul => "*",
                BinaryOp::Div => "/",
                BinaryOp::Mod => "%",
                BinaryOp::Pow => "^",
                _ => op.symbol(),
            };
            format!("({} {} {})", l, sym, r)
        }
        ExprKind::Call { name, args, .. } => emit_call_native(name, args, ctx),
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => format!(
            "(if {} then {} else {})",
            emit_prop_expr(cond, ctx),
            emit_nat_expr(then_branch, ctx),
            emit_nat_expr(else_branch, ctx)
        ),
        _ => emit_native_expr(expr, ctx),
    }
}

fn emit_int_expr(expr: &Expr, ctx: &TypeCtx) -> String {
    match &expr.kind {
        ExprKind::IntLit(v) => {
            if *v < 0 {
                format!("({} : Int)", v)
            } else {
                format!("({} : Int)", v)
            }
        }
        ExprKind::Var(name) => {
            let ty = ctx.infer_type(expr);
            if ty == Type::Nat {
                format!("({} : Int)", name)
            } else {
                name.clone()
            }
        }
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr: inner,
        } => format!("(-{})", emit_int_expr(inner, ctx)),
        ExprKind::Binary { op, left, right } => match op {
            BinaryOp::Pow => format!(
                "({} ^ {})",
                emit_int_expr(left, ctx),
                emit_nat_expr(right, ctx)
            ),
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => {
                format!(
                    "({} {} {})",
                    emit_int_expr(left, ctx),
                    op.symbol(),
                    emit_int_expr(right, ctx)
                )
            }
            _ => emit_native_expr(expr, ctx),
        },
        ExprKind::Call { name, args, .. } => {
            let call = emit_call_native(name, args, ctx);
            let ret = ctx.infer_type(expr);
            if ret == Type::Nat {
                format!("({} : Int)", call)
            } else {
                call
            }
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => format!(
            "(if {} then {} else {})",
            emit_prop_expr(cond, ctx),
            emit_int_expr(then_branch, ctx),
            emit_int_expr(else_branch, ctx)
        ),
        _ => emit_native_expr(expr, ctx),
    }
}

fn emit_call_native(name: &str, args: &[Expr], ctx: &TypeCtx) -> String {
    let lean_name = match name {
        "len" => "efmLen",
        "sum_list" => "efmSumList",
        "min_elem" => "efmMinElem",
        "max_elem" => "efmMaxElem",
        "nth" => "efmNth",
        "dot_list" => "efmDotList",
        "mul_list" => "efmMulList",
        "scale_list" => "efmScaleList",
        "all_le_list" => "efmAllLeList",
        "in_range" => "efmInRange",
        "is_strictly_increasing" => "efmStrictlyInc",
        "is_sidon" => "efmIsSidon",
        "is_sum_free" => "efmIsSumFree",
        other => other,
    };

    let param_tys: Option<Vec<Type>> = match name {
        "len" | "sum_list" | "min_elem" | "max_elem" | "is_strictly_increasing" | "is_sidon"
        | "is_sum_free" => Some(vec![Type::ListInt]),
        "nth" => Some(vec![Type::ListInt, Type::Int]),
        "dot_list" | "mul_list" | "all_le_list" => Some(vec![Type::ListInt, Type::ListInt]),
        "scale_list" => Some(vec![Type::Int, Type::ListInt]),
        "in_range" => Some(vec![Type::ListInt, Type::Int, Type::Int]),
        _ => ctx
            .defs
            .get(name)
            .map(|d| d.params.iter().map(|(_, ty, _)| *ty).collect()),
    };

    let mut parts = Vec::with_capacity(args.len());
    for (idx, arg) in args.iter().enumerate() {
        let target_ty = param_tys
            .as_ref()
            .and_then(|pts| pts.get(idx).copied())
            .unwrap_or_else(|| ctx.infer_type(arg));
        let rendered = match target_ty {
            Type::Nat => emit_nat_expr(arg, ctx),
            Type::Int => emit_int_expr(arg, ctx),
            _ => emit_native_expr(arg, ctx),
        };
        parts.push(rendered);
    }

    if parts.is_empty() {
        lean_name.to_string()
    } else {
        format!("({} {})", lean_name, parts.join(" "))
    }
}

fn emit_native_expr(expr: &Expr, ctx: &TypeCtx) -> String {
    match &expr.kind {
        ExprKind::IntLit(v) => {
            if *v < 0 {
                format!("({} : Int)", v)
            } else {
                v.to_string()
            }
        }
        ExprKind::BoolLit(b) => b.to_string(),
        ExprKind::Var(name) => name.clone(),
        ExprKind::ListLit(items) => {
            let parts: Vec<String> = items.iter().map(|i| emit_int_expr(i, ctx)).collect();
            format!("[{}]", parts.join(", "))
        }
        ExprKind::Unary { op, expr: inner } => match op {
            UnaryOp::Neg => format!("(-{})", emit_int_expr(inner, ctx)),
            UnaryOp::Not => format!("(!{})", emit_native_expr(inner, ctx)),
        },
        ExprKind::Binary { op, left, right } => {
            if ctx.infer_type(expr).is_numeric() {
                if ctx.infer_type(expr) == Type::Nat {
                    emit_nat_expr(expr, ctx)
                } else {
                    emit_int_expr(expr, ctx)
                }
            } else {
                let sym = match op {
                    BinaryOp::Eq => "==",
                    BinaryOp::Ne => "!=",
                    BinaryOp::And => "&&",
                    BinaryOp::Or => "||",
                    _ => op.symbol(),
                };
                format!(
                    "({} {} {})",
                    emit_native_expr(left, ctx),
                    sym,
                    emit_native_expr(right, ctx)
                )
            }
        }
        ExprKind::Call { name, args, .. } => emit_call_native(name, args, ctx),
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => format!(
            "(if {} then {} else {})",
            emit_prop_expr(cond, ctx),
            emit_native_expr(then_branch, ctx),
            emit_native_expr(else_branch, ctx)
        ),
    }
}

fn emit_prop_expr(expr: &Expr, ctx: &TypeCtx) -> String {
    match &expr.kind {
        ExprKind::BoolLit(true) => "True".to_string(),
        ExprKind::BoolLit(false) => "False".to_string(),
        ExprKind::Var(name) => format!("({} = true)", name),
        ExprKind::Call { name, args, .. } => format!("({} = true)", emit_call_native(name, args, ctx)),
        ExprKind::Unary {
            op: UnaryOp::Not,
            expr: inner,
        } => format!("(¬ {})", emit_prop_expr(inner, ctx)),
        ExprKind::Binary { op, left, right } => match op {
            BinaryOp::And => format!(
                "({} ∧ {})",
                emit_prop_expr(left, ctx),
                emit_prop_expr(right, ctx)
            ),
            BinaryOp::Or => format!(
                "({} ∨ {})",
                emit_prop_expr(left, ctx),
                emit_prop_expr(right, ctx)
            ),
            BinaryOp::Implies => format!(
                "({} → {})",
                emit_prop_expr(left, ctx),
                emit_prop_expr(right, ctx)
            ),
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                let lt = ctx.infer_type(left);
                let rt = ctx.infer_type(right);
                let sym = match op {
                    BinaryOp::Eq => "=",
                    BinaryOp::Ne => "≠",
                    BinaryOp::Lt => "<",
                    BinaryOp::Le => "≤",
                    BinaryOp::Gt => ">",
                    BinaryOp::Ge => "≥",
                    _ => unreachable!(),
                };
                if lt.is_numeric() && rt.is_numeric() {
                    format!(
                        "({} {} {})",
                        emit_int_expr(left, ctx),
                        sym,
                        emit_int_expr(right, ctx)
                    )
                } else {
                    format!(
                        "({} {} {})",
                        emit_native_expr(left, ctx),
                        sym,
                        emit_native_expr(right, ctx)
                    )
                }
            }
            _ => format!("({} = true)", emit_native_expr(expr, ctx)),
        },
        _ => format!("({} = true)", emit_native_expr(expr, ctx)),
    }
}

fn emit_sos_nonneg_proof(
    expr: &Expr,
    ctx: &TypeCtx,
    nonneg_vars: &BTreeSet<String>,
    givens: &[GivenBinding],
    preds: &[&Expr],
) -> String {
    if expr_is_syntactically_linear(expr)
        && linear_needs_omega_in_lean(expr, nonneg_vars)
        && is_linearly_nonneg(expr, givens, preds)
    {
        return "(by omega)".to_string();
    }

    match &expr.kind {
        ExprKind::IntLit(v) if *v >= 0 => "(by decide)".to_string(),
        ExprKind::Var(name) => {
            if matches!(ctx.vars.get(name), Some(Type::Nat)) {
                format!("(Int.natCast_nonneg {})", name)
            } else {
                "(by omega)".to_string()
            }
        }
        ExprKind::Binary {
            op: BinaryOp::Add,
            left,
            right,
        } => format!(
            "(Int.add_nonneg {} {})",
            emit_sos_nonneg_proof(left, ctx, nonneg_vars, givens, preds),
            emit_sos_nonneg_proof(right, ctx, nonneg_vars, givens, preds)
        ),
        ExprKind::Binary {
            op: BinaryOp::Mul,
            left,
            right,
        } => {
            if check_cone_nonneg(left, nonneg_vars, givens, preds, ctx.defs).is_ok()
                && check_cone_nonneg(right, nonneg_vars, givens, preds, ctx.defs).is_ok()
            {
                return format!(
                    "(Int.mul_nonneg {} {})",
                    emit_sos_nonneg_proof(left, ctx, nonneg_vars, givens, preds),
                    emit_sos_nonneg_proof(right, ctx, nonneg_vars, givens, preds)
                );
            }
            if let Ok(factors) = decompose_mul_factors(expr) {
                let mut pieces: Vec<(String, String)> = Vec::new();
                for (f, pairs) in &factors.paired {
                    let f_str = emit_int_expr(f, ctx);
                    if *pairs == 1 {
                        pieces.push((
                            format!("({} * {})", f_str, f_str),
                            format!("(efm_sq_nonneg {})", f_str),
                        ));
                    } else {
                        let exp = pairs * 2;
                        pieces.push((
                            format!("({} ^ {})", f_str, exp),
                            format!(
                                "(efm_even_pow_nonneg {} {} : (0 : Int) ≤ {} ^ {})",
                                f_str, pairs, f_str, exp
                            ),
                        ));
                    }
                }
                for r in &factors.odd {
                    pieces.push((
                        emit_int_expr(r, ctx),
                        emit_sos_nonneg_proof(r, ctx, nonneg_vars, givens, preds),
                    ));
                }
                let (rearranged_term, rearranged_proof) = if pieces.is_empty() {
                    ("(1 : Int)".to_string(), "(by decide)".to_string())
                } else {
                    let mut it = pieces.into_iter();
                    let (mut acc_t, mut acc_p) = it.next().unwrap();
                    for (t, p) in it {
                        acc_t = format!("({} * {})", acc_t, t);
                        acc_p = format!("(Int.mul_nonneg {} {})", acc_p, p);
                    }
                    (acc_t, acc_p)
                };
                let expr_str = emit_int_expr(expr, ctx);
                if rearranged_term == expr_str {
                    return rearranged_proof;
                }
                return format!(
                    "(by have _h_nn : (0 : Int) ≤ {} := {}; have _h_eq : {} = {} := (by grind); rw [_h_eq]; exact _h_nn)",
                    rearranged_term, rearranged_proof, expr_str, rearranged_term
                );
            }
            format!(
                "(Int.mul_nonneg {} {})",
                emit_sos_nonneg_proof(left, ctx, nonneg_vars, givens, preds),
                emit_sos_nonneg_proof(right, ctx, nonneg_vars, givens, preds)
            )
        }
        ExprKind::Binary {
            op: BinaryOp::Pow,
            left,
            right,
        } => {
            if let Some(k) = eval_const_int(right) {
                let l_str = emit_int_expr(left, ctx);
                if k >= 0 && k % 2 == 0 {
                    let half = k / 2;
                    return format!(
                        "(efm_even_pow_nonneg {} {} : (0 : Int) ≤ {} ^ {})",
                        l_str, half, l_str, k
                    );
                } else if k >= 0 {
                    return format!(
                        "(efm_pow_nonneg {} {} {})",
                        l_str,
                        k,
                        emit_sos_nonneg_proof(left, ctx, nonneg_vars, givens, preds)
                    );
                }
            }
            "(by omega)".to_string()
        }
        _ => "(by omega)".to_string(),
    }
}

fn emit_cone_pos_proof(
    expr: &Expr,
    nz_expr: &Expr,
    ctx: &TypeCtx,
    nonneg_vars: &BTreeSet<String>,
    givens: &[GivenBinding],
    preds: &[&Expr],
) -> String {
    if expr_is_syntactically_linear(expr) && is_linearly_nonneg(expr, givens, preds) {
        return "(by omega)".to_string();
    }
    if linear_dominates_nonneg(expr, nz_expr, givens, preds) {
        return "(by first | omega | grind)".to_string();
    }
    match &expr.kind {
        ExprKind::IntLit(v) if *v > 0 => "(by decide)".to_string(),
        ExprKind::Var(_) => "(by omega)".to_string(),
        ExprKind::Binary {
            op: BinaryOp::Add,
            left,
            right,
        } => {
            let l_str = emit_int_expr(left, ctx);
            let r_str = emit_int_expr(right, ctx);
            if cone_guaranteed_pos(left, nz_expr, nonneg_vars, givens, preds, ctx.defs) {
                format!(
                    "(efm_add_pos_left {} {} {} {})",
                    l_str,
                    r_str,
                    emit_cone_pos_proof(left, nz_expr, ctx, nonneg_vars, givens, preds),
                    emit_sos_nonneg_proof(right, ctx, nonneg_vars, givens, preds)
                )
            } else {
                format!(
                    "(efm_add_pos_right {} {} {} {})",
                    l_str,
                    r_str,
                    emit_sos_nonneg_proof(left, ctx, nonneg_vars, givens, preds),
                    emit_cone_pos_proof(right, nz_expr, ctx, nonneg_vars, givens, preds)
                )
            }
        }
        ExprKind::Binary {
            op: BinaryOp::Mul,
            left,
            right,
        } => {
            if cone_guaranteed_pos(left, nz_expr, nonneg_vars, givens, preds, ctx.defs)
                && cone_guaranteed_pos(right, nz_expr, nonneg_vars, givens, preds, ctx.defs)
            {
                return format!(
                    "(Int.mul_pos {} {})",
                    emit_cone_pos_proof(left, nz_expr, ctx, nonneg_vars, givens, preds),
                    emit_cone_pos_proof(right, nz_expr, ctx, nonneg_vars, givens, preds)
                );
            }
            if let Ok(factors) = decompose_mul_factors(expr) {
                let mut pieces: Vec<(String, String)> = Vec::new();
                for (f, pairs) in &factors.paired {
                    let f_str = emit_int_expr(f, ctx);
                    let nz_proof = if polys_up_to_sign_eq(f, nz_expr) {
                        "(by grind)".to_string()
                    } else {
                        let rec = emit_cone_pos_proof(f, nz_expr, ctx, nonneg_vars, givens, preds);
                        format!("(by have _hpos : (0 : Int) < {} := {}; omega)", f_str, rec)
                    };
                    if *pairs == 1 {
                        pieces.push((
                            format!("({} * {})", f_str, f_str),
                            format!("(efm_sq_pos {} {})", f_str, nz_proof),
                        ));
                    } else {
                        let exp = pairs * 2;
                        let m = pairs - 1;
                        pieces.push((
                            format!("({} ^ {})", f_str, exp),
                            format!(
                                "(efm_even_pow_pos {} {} {} : (0 : Int) < {} ^ {})",
                                f_str, nz_proof, m, f_str, exp
                            ),
                        ));
                    }
                }
                for r in &factors.odd {
                    pieces.push((
                        emit_int_expr(r, ctx),
                        emit_cone_pos_proof(r, nz_expr, ctx, nonneg_vars, givens, preds),
                    ));
                }
                let (rearranged_term, rearranged_proof) = if pieces.is_empty() {
                    ("(1 : Int)".to_string(), "(by decide)".to_string())
                } else {
                    let mut it = pieces.into_iter();
                    let (mut acc_t, mut acc_p) = it.next().unwrap();
                    for (t, p) in it {
                        acc_t = format!("({} * {})", acc_t, t);
                        acc_p = format!("(Int.mul_pos {} {})", acc_p, p);
                    }
                    (acc_t, acc_p)
                };
                let expr_str = emit_int_expr(expr, ctx);
                if rearranged_term == expr_str {
                    return rearranged_proof;
                }
                return format!(
                    "(by have _h_pos : (0 : Int) < {} := {}; have _h_eq : {} = {} := (by grind); rw [_h_eq]; exact _h_pos)",
                    rearranged_term, rearranged_proof, expr_str, rearranged_term
                );
            }
            format!(
                "(Int.mul_pos {} {})",
                emit_cone_pos_proof(left, nz_expr, ctx, nonneg_vars, givens, preds),
                emit_cone_pos_proof(right, nz_expr, ctx, nonneg_vars, givens, preds)
            )
        }
        ExprKind::Binary {
            op: BinaryOp::Pow,
            left,
            right,
        } => {
            if let Some(k) = eval_const_int(right) {
                let l_str = emit_int_expr(left, ctx);
                if k == 0 {
                    return "(by decide)".to_string();
                } else if k > 0 && k % 2 == 0 {
                    let m = (k / 2) - 1;
                    if polys_up_to_sign_eq(left, nz_expr) {
                        return format!(
                            "(efm_even_pow_pos {} (by grind) {} : (0 : Int) < {} ^ {})",
                            l_str, m, l_str, k
                        );
                    } else {
                        let rec = emit_cone_pos_proof(left, nz_expr, ctx, nonneg_vars, givens, preds);
                        return format!(
                            "(efm_even_pow_pos {} (by have _hpos : (0 : Int) < {} := {}; omega) {} : (0 : Int) < {} ^ {})",
                            l_str, l_str, rec, m, l_str, k
                        );
                    }
                } else if k > 0 {
                    return format!(
                        "(efm_pow_pos {} {} {})",
                        l_str,
                        k,
                        emit_cone_pos_proof(left, nz_expr, ctx, nonneg_vars, givens, preds)
                    );
                }
            }
            "(by omega)".to_string()
        }
        _ => "(by omega)".to_string(),
    }
}

fn render_case_guards_and_projs(
    guards: &[Expr],
    hyp_name: &str,
    ctx: &TypeCtx,
) -> (String, String) {
    fn join_and(parts: &[String]) -> String {
        if parts.len() == 1 {
            parts[0].clone()
        } else {
            format!("({} ∧ {})", parts[0], join_and(&parts[1..]))
        }
    }
    let parts: Vec<String> = guards.iter().map(|g| emit_prop_expr(g, ctx)).collect();
    let prop = join_and(&parts);
    if parts.len() == 1 {
        return (prop, hyp_name.to_string());
    }
    let mut projs = Vec::with_capacity(parts.len());
    let mut prefix = hyp_name.to_string();
    for idx in 0..parts.len() {
        if idx + 1 == parts.len() {
            projs.push(prefix.clone());
        } else {
            projs.push(format!("{}.1", prefix));
            prefix = format!("{}.2", prefix);
        }
    }
    (prop, projs.join(" "))
}

fn collect_def_names_in_expr(expr: &Expr, defs: &HashMap<String, &DefDecl>, out: &mut Vec<String>) {
    match &expr.kind {
        ExprKind::Call { name, args, .. } => {
            if let Some(d) = defs.get(name) {
                if !out.contains(name) {
                    out.push(name.clone());
                    collect_def_names_in_expr(&d.body, defs, out);
                }
            }
            for a in args {
                collect_def_names_in_expr(a, defs, out);
            }
        }
        ExprKind::Unary { expr, .. } => collect_def_names_in_expr(expr, defs, out),
        ExprKind::Binary { left, right, .. } => {
            collect_def_names_in_expr(left, defs, out);
            collect_def_names_in_expr(right, defs, out);
        }
        ExprKind::ListLit(items) => {
            for i in items {
                collect_def_names_in_expr(i, defs, out);
            }
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_def_names_in_expr(cond, defs, out);
            collect_def_names_in_expr(then_branch, defs, out);
            collect_def_names_in_expr(else_branch, defs, out);
        }
        _ => {}
    }
}

fn extract_ineq_sides(expr: &Expr) -> Option<(&Expr, &Expr, bool)> {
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

fn rename_vars_in_just(just: &Justification, map: &HashMap<String, String>) -> Justification {
    match just {
        Justification::Unproven
        | Justification::Eval
        | Justification::Linear
        | Justification::Ring => just.clone(),
        Justification::Sos(e) => Justification::Sos(rename_vars_in_expr(e, map)),
        Justification::PosMul {
            multiplier,
            mult_claim,
            mult_span,
            zero_claim,
        } => Justification::PosMul {
            multiplier: rename_vars_in_expr(multiplier, map),
            mult_claim: mult_claim.clone(),
            mult_span: *mult_span,
            zero_claim: zero_claim.clone(),
        },
        Justification::Witness(items) => Justification::Witness(items.clone()),
        Justification::Cases(refs) => Justification::Cases(refs.clone()),
        Justification::From(refs) => Justification::From(refs.clone()),
        Justification::WlogOrder {
            vars,
            ordered_claim,
            claim_span,
        } => Justification::WlogOrder {
            vars: vars
                .iter()
                .map(|(v, s)| (map.get(v).cloned().unwrap_or_else(|| v.clone()), *s))
                .collect(),
            ordered_claim: ordered_claim.clone(),
            claim_span: *claim_span,
        },
        Justification::Induction {
            var,
            var_span,
            base,
            base_span,
            step,
            step_span,
        } => Justification::Induction {
            var: map.get(var).cloned().unwrap_or_else(|| var.clone()),
            var_span: *var_span,
            base: base.clone(),
            base_span: *base_span,
            step: step.clone(),
            step_span: *step_span,
        },
    }
}

fn collect_cited_claims(
    just: &Justification,
    claim_lookup: &HashMap<String, &ClaimDecl>,
    order: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    let refs: Vec<&str> = match just {
        Justification::PosMul {
            mult_claim,
            zero_claim,
            ..
        } => match zero_claim {
            Some((zc, _)) => vec![mult_claim.as_str(), zc.as_str()],
            None => vec![mult_claim.as_str()],
        },
        Justification::Cases(rs) | Justification::From(rs) => {
            rs.iter().map(|(s, _)| s.as_str()).collect()
        }
        Justification::WlogOrder { ordered_claim, .. } => vec![ordered_claim.as_str()],
        Justification::Induction { base, step, .. } => vec![base.as_str(), step.as_str()],
        _ => Vec::new(),
    };
    for name in refs {
        if let Some(c) = claim_lookup.get(name) {
            if !seen.contains(name) {
                seen.insert(name.to_string());
                collect_cited_claims(&c.justification, claim_lookup, order, seen);
                order.push(name.to_string());
            }
        }
    }
}

fn emit_int_gap_term(lhs: &Expr, rhs: &Expr, strict: bool, ctx: &TypeCtx) -> String {
    let raw = format!("({} - {})", emit_int_expr(lhs, ctx), emit_int_expr(rhs, ctx));
    if strict {
        format!("({} - (1 : Int))", raw)
    } else {
        raw
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_wlog_order_tactic(
    vars: &[(String, Span)],
    ordered_claim: &str,
    goal: &Expr,
    ctx: &TypeCtx,
    nonneg_vars: &BTreeSet<String>,
    givens: &[GivenBinding],
    preds: &[&Expr],
    claim_lookup: &HashMap<String, &ClaimDecl>,
    emitted_quantified: &[String],
) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(ord_decl) = claim_lookup.get(ordered_claim) else {
        lines.push("sorry".to_string());
        return lines;
    };
    let Some((goal_lhs, goal_rhs, goal_strict)) = extract_ineq_sides(goal) else {
        lines.push("sorry".to_string());
        return lines;
    };
    let Some((ord_lhs, ord_rhs, ord_strict)) = extract_ineq_sides(&ord_decl.goal) else {
        lines.push("sorry".to_string());
        return lines;
    };
    if vars.len() < 2 {
        lines.push("sorry".to_string());
        return lines;
    }
    let Some(&var_ty) = ctx.vars.get(&vars[0].0) else {
        lines.push("sorry".to_string());
        return lines;
    };

    let k = vars.len();
    let ty_str = emit_type(var_ty);
    let var_names: Vec<String> = vars.iter().map(|(n, _)| n.clone()).collect();
    let var_set: HashSet<&str> = var_names.iter().map(|s| s.as_str()).collect();
    let as_int = |name: &str| -> String {
        if var_ty == Type::Nat {
            format!("({} : Int)", name)
        } else {
            name.to_string()
        }
    };

    let w_params: Vec<String> = (0..k).map(|i| format!("_w{}", i)).collect();
    let w_binders: Vec<String> = w_params
        .iter()
        .map(|w| format!("({} : {})", w, ty_str))
        .collect();
    let mut w_rename = HashMap::new();
    for (v, w) in var_names.iter().zip(w_params.iter()) {
        w_rename.insert(v.clone(), w.clone());
    }

    let mut gap_vars = ctx.vars.clone();
    for v in &var_names {
        gap_vars.remove(v);
    }
    for w in &w_params {
        gap_vars.insert(w.clone(), var_ty);
    }
    let gap_ctx = TypeCtx {
        vars: gap_vars,
        defs: ctx.defs,
        witnesses: ctx.witnesses,
        simp_safe_defs: ctx.simp_safe_defs,
    };

    let gl_w = rename_vars_in_expr(goal_lhs, &w_rename);
    let gr_w = rename_vars_in_expr(goal_rhs, &w_rename);
    let gap_body = emit_int_gap_term(&gl_w, &gr_w, goal_strict, &gap_ctx);
    lines.push(format!(
        "let gap_fn := fun {} => {}",
        w_binders.join(" "),
        gap_body
    ));

    let order_arrows: Vec<String> = (0..k - 1)
        .map(|i| format!("({} ≥ {})", w_params[i], w_params[i + 1]))
        .collect();
    lines.push(format!(
        "have h_wlog_ord : ∀ {}, {} → (0 : Int) ≤ gap_fn {} := by",
        w_binders.join(" "),
        order_arrows.join(" → "),
        w_params.join(" ")
    ));
    let hw_names: Vec<String> = (0..k - 1).map(|i| format!("_hw{}", i)).collect();
    lines.push(format!("  intro {} {}", w_params.join(" "), hw_names.join(" ")));

    let is_form2 = ord_decl.givens.len() == k - 1
        && ord_decl.extra_guards.is_empty()
        && ord_decl.assumes.is_empty();

    let mut ord_map = HashMap::new();
    let mut ord_vars = ctx.vars.clone();
    for v in &var_names {
        ord_vars.remove(v);
    }
    let mut ord_nonneg: BTreeSet<String> = nonneg_vars
        .iter()
        .filter(|v| !var_set.contains(v.as_str()))
        .cloned()
        .collect();
    let mut ord_givens: Vec<GivenBinding> = givens
        .iter()
        .filter(|g| !var_set.contains(g.name.as_str()))
        .cloned()
        .collect();
    let mut hw_sub_names = Vec::new();
    let mut owned_ord_preds: Vec<Expr> = Vec::new();

    if is_form2 {
        for j in 0..k - 1 {
            let g_var = format!("_g{}", j);
            lines.push(format!(
                "  let {} : Nat := Int.toNat ({} - {})",
                g_var,
                as_int(&w_params[j]),
                as_int(&w_params[j + 1])
            ));
            lines.push(format!(
                "  have _hg{} : ({} : Int) = {} - {} := by omega",
                j,
                g_var,
                as_int(&w_params[j]),
                as_int(&w_params[j + 1])
            ));
            ord_map.insert(ord_decl.givens[j].name.clone(), g_var.clone());
            ord_vars.insert(g_var.clone(), Type::Nat);
            ord_nonneg.insert(g_var.clone());
            ord_givens.push(GivenBinding {
                name: g_var,
                ty: Type::Nat,
                guard: None,
                span: ord_decl.givens[j].span,
            });
        }
        let smallest_w = &w_params[k - 1];
        ord_map.insert(var_names[k - 1].clone(), smallest_w.clone());
        ord_vars.insert(smallest_w.clone(), var_ty);
        if var_ty == Type::Nat {
            ord_nonneg.insert(smallest_w.clone());
        }
        ord_givens.push(GivenBinding {
            name: smallest_w.clone(),
            ty: var_ty,
            guard: None,
            span: vars[k - 1].1,
        });

        for i in 0..k - 1 {
            let mut sum_terms = vec![as_int(smallest_w)];
            for j in i..k - 1 {
                sum_terms.push(format!("(_g{} : Int)", j));
            }
            let hname = format!("_hw_sub_{}", i);
            lines.push(format!(
                "  have {} : {} = {} := by omega",
                hname,
                as_int(&w_params[i]),
                sum_terms.join(" + ")
            ));
            hw_sub_names.push(hname);
        }
    } else {
        ord_map = w_rename.clone();
        if ord_decl.givens.len() == k {
            for (g, w) in ord_decl.givens.iter().zip(w_params.iter()) {
                ord_map.insert(g.name.clone(), w.clone());
            }
        }
        ord_vars = gap_ctx.vars.clone();
        for (i, w) in w_params.iter().enumerate() {
            if var_ty == Type::Nat {
                ord_nonneg.insert(w.clone());
            }
            ord_givens.push(GivenBinding {
                name: w.clone(),
                ty: var_ty,
                guard: None,
                span: vars[i].1,
            });
        }
        for g in &ord_decl.givens {
            if let Some(gd) = &g.guard {
                owned_ord_preds.push(rename_vars_in_expr(gd, &ord_map));
            }
        }
        for eg in &ord_decl.extra_guards {
            owned_ord_preds.push(rename_vars_in_expr(eg, &ord_map));
        }
        for a in &ord_decl.assumes {
            owned_ord_preds.push(rename_vars_in_expr(&a.expr, &ord_map));
        }
    }

    let ord_ctx = TypeCtx {
        vars: ord_vars,
        defs: ctx.defs,
        witnesses: ctx.witnesses,
        simp_safe_defs: ctx.simp_safe_defs,
    };
    if !is_form2 {
        for (idx, p) in owned_ord_preds.iter().enumerate() {
            lines.push(format!(
                "  have _hord_g_{} : {} := by first | omega | grind",
                idx,
                emit_prop_expr(p, &ord_ctx)
            ));
        }
    }

    let mut ord_preds: Vec<&Expr> = preds.to_vec();
    ord_preds.extend(owned_ord_preds.iter());

    let mut dep_order = Vec::new();
    let mut dep_seen = HashSet::new();
    collect_cited_claims(&ord_decl.justification, claim_lookup, &mut dep_order, &mut dep_seen);

    let mut local_claims: HashMap<String, ClaimDecl> = HashMap::new();
    for dep_name in &dep_order {
        if let Some(dc) = claim_lookup.get(dep_name) {
            let renamed = ClaimDecl {
                name: dc.name.clone(),
                name_span: dc.name_span,
                givens: dc.givens.clone(),
                extra_guards: dc
                    .extra_guards
                    .iter()
                    .map(|e| rename_vars_in_expr(e, &ord_map))
                    .collect(),
                assumes: dc
                    .assumes
                    .iter()
                    .map(|a| AssumeDecl {
                        label: a.label.clone(),
                        expr: rename_vars_in_expr(&a.expr, &ord_map),
                        span: a.span,
                    })
                    .collect(),
                goal: rename_vars_in_expr(&dc.goal, &ord_map),
                goal_span: dc.goal_span,
                justification: rename_vars_in_just(&dc.justification, &ord_map),
                just_span: dc.just_span,
            };
            local_claims.insert(dep_name.clone(), renamed);
        }
    }
    let local_claim_lookup: HashMap<String, &ClaimDecl> = local_claims
        .iter()
        .map(|(k, v)| (k.clone(), v))
        .collect();

    let mut local_emitted_quantified = emitted_quantified.to_vec();
    for dep_name in &dep_order {
        if let Some(dc) = local_claim_lookup.get(dep_name) {
            let mut dep_vars = ord_ctx.vars.clone();
            let mut dep_nonneg = ord_nonneg.clone();
            let mut dep_givens = ord_givens.clone();
            let mut dep_cbinders = Vec::new();
            let mut dep_intros = Vec::new();
            let dep_ctx_pre = TypeCtx {
                vars: dep_vars.clone(),
                defs: ctx.defs,
                witnesses: ctx.witnesses,
                simp_safe_defs: ctx.simp_safe_defs,
            };
            for g in &dc.givens {
                dep_vars.insert(g.name.clone(), g.ty);
                if g.ty == Type::Nat {
                    dep_nonneg.insert(g.name.clone());
                }
                dep_givens.push(g.clone());
                dep_cbinders.push(format!("({} : {})", g.name, emit_type(g.ty)));
                dep_intros.push(g.name.clone());
                if let Some(guard) = &g.guard {
                    let hname = format!("hc_{}", g.name);
                    dep_cbinders.push(format!("({} : {})", hname, emit_prop_expr(guard, &dep_ctx_pre)));
                    dep_intros.push(hname);
                }
            }
            let dep_ctx = TypeCtx {
                vars: dep_vars,
                defs: ctx.defs,
                witnesses: ctx.witnesses,
                simp_safe_defs: ctx.simp_safe_defs,
            };
            for (i, eg) in dc.extra_guards.iter().enumerate() {
                let hname = format!("hcw_{}", i + 1);
                dep_cbinders.push(format!("({} : {})", hname, emit_prop_expr(eg, &dep_ctx)));
                dep_intros.push(hname);
            }
            for a in &dc.assumes {
                dep_cbinders.push(format!("({} : {})", a.label, emit_prop_expr(&a.expr, &dep_ctx)));
                dep_intros.push(a.label.clone());
            }
            let mut dep_preds = ord_preds.clone();
            for g in &dc.givens {
                if let Some(guard) = &g.guard {
                    dep_preds.push(guard);
                }
            }
            for eg in &dc.extra_guards {
                dep_preds.push(eg);
            }
            for a in &dc.assumes {
                dep_preds.push(&a.expr);
            }
            let dep_type = if dep_cbinders.is_empty() {
                emit_prop_expr(&dc.goal, &dep_ctx)
            } else {
                format!(
                    "∀ {}, {}",
                    dep_cbinders.join(" "),
                    emit_prop_expr(&dc.goal, &dep_ctx)
                )
            };
            lines.push(format!("  have {} : {} := by", dc.name, dep_type));
            for subline in emit_tactic(
                &dc.justification,
                &dc.goal,
                &dep_intros,
                &dep_ctx,
                &dep_nonneg,
                &dep_givens,
                &dep_preds,
                &local_claim_lookup,
                &local_emitted_quantified,
            ) {
                lines.push(format!("    {}", subline));
            }
            if !dep_cbinders.is_empty() {
                local_emitted_quantified.push(dc.name.clone());
            }
        }
    }

    let renamed_ord_goal = rename_vars_in_expr(&ord_decl.goal, &ord_map);
    let renamed_ord_just = rename_vars_in_just(&ord_decl.justification, &ord_map);
    lines.push(format!(
        "  have _h_ord : {} := by",
        emit_prop_expr(&renamed_ord_goal, &ord_ctx)
    ));
    for subline in emit_tactic(
        &renamed_ord_just,
        &renamed_ord_goal,
        &[],
        &ord_ctx,
        &ord_nonneg,
        &ord_givens,
        &ord_preds,
        &local_claim_lookup,
        &local_emitted_quantified,
    ) {
        lines.push(format!("    {}", subline));
    }

    let renamed_ord_lhs = rename_vars_in_expr(ord_lhs, &ord_map);
    let renamed_ord_rhs = rename_vars_in_expr(ord_rhs, &ord_map);
    let ord_gap_term = emit_int_gap_term(&renamed_ord_lhs, &renamed_ord_rhs, ord_strict, &ord_ctx);
    lines.push(format!(
        "  have _h_ord_gap : gap_fn {} = {} := by",
        w_params.join(" "),
        ord_gap_term
    ));
    if is_form2 {
        let mut simp_args = vec!["gap_fn".to_string()];
        simp_args.extend(hw_sub_names);
        lines.push(format!("    simp only [{}]", simp_args.join(", ")));
        lines.push("    try grind".to_string());
    } else {
        lines.push("    dsimp [gap_fn]".to_string());
        lines.push("    try grind".to_string());
    }
    lines.push("  omega".to_string());

    for i in 0..k - 1 {
        let mut sw = w_params.clone();
        sw.swap(i, i + 1);
        lines.push(format!(
            "have h_wlog_swap_{} : ∀ {}, gap_fn {} = gap_fn {} := by",
            i,
            w_binders.join(" "),
            w_params.join(" "),
            sw.join(" ")
        ));
        lines.push(format!("  intro {}", w_params.join(" ")));
        lines.push("  dsimp [gap_fn]".to_string());
        lines.push("  grind".to_string());
    }

    let mut cur = var_names.clone();
    let mut step = 0usize;
    let mut step_eqs = Vec::new();
    for pass in 0..k - 1 {
        for j in 0..(k - 1 - pass) {
            let x = cur[j].clone();
            let y = cur[j + 1].clone();
            let nx = format!("_s{}_a", step);
            let ny = format!("_s{}_b", step);
            let cur_before = cur.join(" ");
            cur[j] = nx.clone();
            cur[j + 1] = ny.clone();
            let cur_after = cur.join(" ");
            lines.push(format!(
                "let {} : {} := if {} ≥ {} then {} else {}",
                nx, ty_str, x, y, x, y
            ));
            lines.push(format!(
                "let {} : {} := if {} ≥ {} then {} else {}",
                ny, ty_str, x, y, y, x
            ));
            lines.push(format!(
                "have _hs{} : (({} ≥ {} ∧ (({} = {} ∧ {} = {}) ∨ ({} = {} ∧ {} = {}))) ∧ gap_fn {} = gap_fn {}) := by",
                step, nx, ny, nx, x, ny, y, nx, y, ny, x, cur_before, cur_after
            ));
            lines.push(format!("  by_cases _hcmp : {} ≥ {}", x, y));
            lines.push(format!(
                "  · exact ⟨⟨by simp [{}, {}, _hcmp], Or.inl ⟨by simp [{}, {}, _hcmp], by simp [{}, {}, _hcmp]⟩⟩, by simp [{}, {}, _hcmp]⟩",
                nx, ny, nx, ny, nx, ny, nx, ny
            ));
            lines.push(format!(
                "  · exact ⟨⟨by simp [{}, {}, _hcmp]; omega, Or.inr ⟨by simp [{}, {}, _hcmp], by simp [{}, {}, _hcmp]⟩⟩, by simp [{}, {}, _hcmp]; exact h_wlog_swap_{} {}⟩",
                nx, ny, nx, ny, nx, ny, nx, ny, j, cur_before
            ));
            step_eqs.push(format!("_hs{}.2", step));
            step += 1;
        }
    }

    let mut eq_iter = step_eqs.into_iter().rev();
    let mut eq_chain = eq_iter.next().unwrap_or_else(|| "rfl".to_string());
    for prev in eq_iter {
        eq_chain = format!("{}.trans ({})", prev, eq_chain);
    }
    lines.push(format!(
        "have _h_wlog_eq : gap_fn {} = gap_fn {} := {}",
        var_names.join(" "),
        cur.join(" "),
        eq_chain
    ));

    let omega_args: Vec<&str> = (0..k - 1).map(|_| "(by omega)").collect();
    lines.push(format!(
        "have _h_wlog_sorted : (0 : Int) ≤ gap_fn {} := h_wlog_ord {} {}",
        cur.join(" "),
        cur.join(" "),
        omega_args.join(" ")
    ));
    lines.push(format!(
        "have _h_wlog_goal : (0 : Int) ≤ gap_fn {} := by omega",
        var_names.join(" ")
    ));
    lines.push("dsimp [gap_fn] at _h_wlog_goal".to_string());
    lines.push("omega".to_string());
    lines
}

fn is_zero_cmp_var(cond: &Expr, var: &str) -> bool {
    match &cond.kind {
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

fn is_nonzero_cmp_var(cond: &Expr, var: &str) -> bool {
    match &cond.kind {
        ExprKind::Binary {
            op: BinaryOp::Ne,
            left,
            right,
        } => {
            matches!((&left.kind, &right.kind), (ExprKind::Var(v), ExprKind::IntLit(0)) if v == var)
                || matches!((&left.kind, &right.kind), (ExprKind::IntLit(0), ExprKind::Var(v)) if v == var)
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
        _ => false,
    }
}

fn expr_calls_fn(expr: &Expr, fn_name: &str) -> bool {
    match &expr.kind {
        ExprKind::Call { name, args, .. } => {
            name == fn_name || args.iter().any(|a| expr_calls_fn(a, fn_name))
        }
        ExprKind::ListLit(items) => items.iter().any(|e| expr_calls_fn(e, fn_name)),
        ExprKind::Unary { expr, .. } => expr_calls_fn(expr, fn_name),
        ExprKind::Binary { left, right, .. } => {
            expr_calls_fn(left, fn_name) || expr_calls_fn(right, fn_name)
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            expr_calls_fn(cond, fn_name)
                || expr_calls_fn(then_branch, fn_name)
                || expr_calls_fn(else_branch, fn_name)
        }
        ExprKind::IntLit(_) | ExprKind::BoolLit(_) | ExprKind::Var(_) => false,
    }
}

fn is_var_minus_one(expr: &Expr, var: &str) -> bool {
    matches!(
        &expr.kind,
        ExprKind::Binary {
            op: BinaryOp::Sub,
            left,
            right,
        } if matches!(&left.kind, ExprKind::Var(v) if v == var)
            && matches!(right.kind, ExprKind::IntLit(1))
    )
}

fn all_calls_are_pred(expr: &Expr, fn_name: &str, var: &str) -> bool {
    match &expr.kind {
        ExprKind::Call { name, args, .. } => {
            if name == fn_name {
                args.len() == 1 && is_var_minus_one(&args[0], var)
            } else {
                args.iter().all(|a| all_calls_are_pred(a, fn_name, var))
            }
        }
        ExprKind::ListLit(items) => items.iter().all(|e| all_calls_are_pred(e, fn_name, var)),
        ExprKind::Unary { expr, .. } => all_calls_are_pred(expr, fn_name, var),
        ExprKind::Binary { left, right, .. } => {
            all_calls_are_pred(left, fn_name, var) && all_calls_are_pred(right, fn_name, var)
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            all_calls_are_pred(cond, fn_name, var)
                && all_calls_are_pred(then_branch, fn_name, var)
                && all_calls_are_pred(else_branch, fn_name, var)
        }
        ExprKind::IntLit(_) | ExprKind::BoolLit(_) | ExprKind::Var(_) => true,
    }
}

fn rewrite_structural_succ(expr: &Expr, fn_name: &str, param_name: &str, pred_name: &str) -> Expr {
    let kind = match &expr.kind {
        ExprKind::IntLit(v) => ExprKind::IntLit(*v),
        ExprKind::BoolLit(b) => ExprKind::BoolLit(*b),
        ExprKind::Var(n) => ExprKind::Var(n.clone()),
        ExprKind::ListLit(items) => ExprKind::ListLit(
            items
                .iter()
                .map(|e| rewrite_structural_succ(e, fn_name, param_name, pred_name))
                .collect(),
        ),
        ExprKind::Unary { op, expr: inner } => ExprKind::Unary {
            op: *op,
            expr: Box::new(rewrite_structural_succ(inner, fn_name, param_name, pred_name)),
        },
        ExprKind::Binary { op, left, right } => ExprKind::Binary {
            op: *op,
            left: Box::new(rewrite_structural_succ(left, fn_name, param_name, pred_name)),
            right: Box::new(rewrite_structural_succ(right, fn_name, param_name, pred_name)),
        },
        ExprKind::Call {
            name,
            name_span,
            args,
        } => {
            if name == fn_name && args.len() == 1 && is_var_minus_one(&args[0], param_name) {
                ExprKind::Call {
                    name: name.clone(),
                    name_span: *name_span,
                    args: vec![Expr {
                        kind: ExprKind::Var(pred_name.to_string()),
                        span: args[0].span,
                    }],
                }
            } else {
                ExprKind::Call {
                    name: name.clone(),
                    name_span: *name_span,
                    args: args
                        .iter()
                        .map(|a| rewrite_structural_succ(a, fn_name, param_name, pred_name))
                        .collect(),
                }
            }
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => ExprKind::If {
            cond: Box::new(rewrite_structural_succ(cond, fn_name, param_name, pred_name)),
            then_branch: Box::new(rewrite_structural_succ(
                then_branch,
                fn_name,
                param_name,
                pred_name,
            )),
            else_branch: Box::new(rewrite_structural_succ(
                else_branch,
                fn_name,
                param_name,
                pred_name,
            )),
        },
    };
    Expr {
        kind,
        span: expr.span,
    }
}

fn try_extract_structural_nat_def(d: &DefDecl) -> Option<(String, Expr, Expr)> {
    if d.params.len() != 1 || !matches!(d.params[0].1, Type::Nat) {
        return None;
    }
    let param = &d.params[0].0;
    let ExprKind::If {
        cond,
        then_branch,
        else_branch,
    } = &d.body.kind
    else {
        return None;
    };
    let (zero_raw, succ_raw) = if is_zero_cmp_var(cond, param) {
        (then_branch.as_ref(), else_branch.as_ref())
    } else if is_nonzero_cmp_var(cond, param) {
        (else_branch.as_ref(), then_branch.as_ref())
    } else {
        return None;
    };
    if expr_calls_fn(zero_raw, &d.name) || !all_calls_are_pred(succ_raw, &d.name, param) {
        return None;
    }
    let mut zero_sub = HashMap::new();
    zero_sub.insert(
        param.clone(),
        Expr {
            kind: ExprKind::IntLit(0),
            span: d.body.span,
        },
    );
    let zero_expr = subst_exprs_in_expr(zero_raw, &zero_sub);
    let succ_expr = rewrite_structural_succ(succ_raw, &d.name, param, "_efm_pred");
    Some((param.clone(), zero_expr, succ_expr))
}

fn collect_claim_defs(c: &ClaimDecl, defs: &HashMap<String, &DefDecl>, out: &mut Vec<String>) {
    for g in &c.givens {
        if let Some(guard) = &g.guard {
            collect_def_names_in_expr(guard, defs, out);
        }
    }
    for eg in &c.extra_guards {
        collect_def_names_in_expr(eg, defs, out);
    }
    for a in &c.assumes {
        collect_def_names_in_expr(&a.expr, defs, out);
    }
    collect_def_names_in_expr(&c.goal, defs, out);
}

fn expr_has_free_var(expr: &Expr, free_vars: &HashSet<&str>) -> bool {
    if free_vars.is_empty() {
        return false;
    }
    match &expr.kind {
        ExprKind::IntLit(_) | ExprKind::BoolLit(_) => false,
        ExprKind::Var(name) => free_vars.contains(name.as_str()),
        ExprKind::ListLit(items) => items.iter().any(|e| expr_has_free_var(e, free_vars)),
        ExprKind::Unary { expr: inner, .. } => expr_has_free_var(inner, free_vars),
        ExprKind::Binary { left, right, .. } => {
            expr_has_free_var(left, free_vars) || expr_has_free_var(right, free_vars)
        }
        ExprKind::Call { args, .. } => args.iter().any(|a| expr_has_free_var(a, free_vars)),
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            expr_has_free_var(cond, free_vars)
                || expr_has_free_var(then_branch, free_vars)
                || expr_has_free_var(else_branch, free_vars)
        }
    }
}

/// Build an exact Lean `And.intro` proof term matching `goal`'s conjunction
/// associativity from cited claims (EFM parses `a and b and c` left-associatively,
/// whereas Lean's `⟨a, b, c⟩` constructs right-associative `And` trees).
fn build_conjunction_exact_term(goal: &Expr, cited: &[(&str, &Expr)]) -> Option<String> {
    let goal_canon = goal.canonical_text();
    if let Some((name, _)) = cited.iter().find(|(_, cg)| cg.canonical_text() == goal_canon) {
        return Some((*name).to_string());
    }
    if let ExprKind::Binary {
        op: BinaryOp::And,
        left,
        right,
    } = &goal.kind
    {
        let l = build_conjunction_exact_term(left, cited)?;
        let r = build_conjunction_exact_term(right, cited)?;
        return Some(format!("(And.intro {} {})", l, r));
    }
    None
}

fn format_clear_quantified(emitted_quantified: &[String], keep: &[&str]) -> String {
    let mut out = String::new();
    for name in emitted_quantified {
        if !keep.contains(&name.as_str()) {
            out.push_str(&format!("try clear {}; ", name));
        }
    }
    out
}

fn format_from_claim_ref(
    c: &ClaimDecl,
    givens: &[GivenBinding],
    preds: &[&Expr],
    clear_q: &str,
) -> String {
    if c.givens.is_empty() && c.extra_guards.is_empty() {
        return c.name.clone();
    }
    let guard_proof = format!("(by {}first | assumption | rfl | omega | grind)", clear_q);
    let mut args = Vec::with_capacity(c.givens.len() + c.extra_guards.len());
    if let Some(pairs) = crate::checker::resolve_from_claim_instantiation(c, givens, preds) {
        for (cg, (_cg_name, outer)) in c.givens.iter().zip(pairs.iter()) {
            if matches!((outer.ty, cg.ty), (Type::Nat, Type::Int)) {
                args.push(format!("(({} : Nat) : Int)", outer.name));
            } else {
                args.push(outer.name.clone());
            }
            if cg.guard.is_some() {
                args.push(guard_proof.clone());
            }
        }
        for _ in &c.extra_guards {
            args.push(guard_proof.clone());
        }
        return format!("({} {})", c.name, args.join(" "));
    }
    for cg in &c.givens {
        let enclosing_ty = givens
            .iter()
            .rev()
            .find(|eg| eg.name == cg.name)
            .map(|eg| eg.ty);
        if matches!((enclosing_ty, cg.ty), (Some(Type::Nat), Type::Int)) {
            args.push(format!("(({} : Nat) : Int)", cg.name));
        } else {
            args.push(cg.name.clone());
        }
        if cg.guard.is_some() {
            args.push(guard_proof.clone());
        }
    }
    for _ in &c.extra_guards {
        args.push(guard_proof.clone());
    }
    format!("({} {})", c.name, args.join(" "))
}

fn emit_tactic(
    just: &Justification,
    goal: &Expr,
    intro_names: &[String],
    ctx: &TypeCtx,
    nonneg_vars: &BTreeSet<String>,
    givens: &[GivenBinding],
    preds: &[&Expr],
    claim_lookup: &HashMap<String, &ClaimDecl>,
    emitted_quantified: &[String],
) -> Vec<String> {
    let mut lines = Vec::new();
    if !intro_names.is_empty() {
        lines.push(format!("intro {}", intro_names.join(" ")));
    }

    let mut used_defs = Vec::new();
    collect_def_names_in_expr(goal, ctx.defs, &mut used_defs);
    for p in preds {
        collect_def_names_in_expr(p, ctx.defs, &mut used_defs);
    }
    if let Justification::Induction { base, step, .. } = just {
        if let Some(b) = claim_lookup.get(base) {
            collect_claim_defs(b, ctx.defs, &mut used_defs);
        }
        if let Some(s) = claim_lookup.get(step) {
            collect_claim_defs(s, ctx.defs, &mut used_defs);
        }
    }

    let safe_defs: Vec<String> = used_defs
        .iter()
        .filter(|d| ctx.simp_safe_defs.contains(*d))
        .cloned()
        .collect();
    let wf_defs: Vec<String> = used_defs
        .iter()
        .filter(|d| !ctx.simp_safe_defs.contains(*d))
        .cloned()
        .collect();

    let simp_args = if safe_defs.is_empty() {
        None
    } else {
        Some(format!(
            "{}, Int.natCast_add, Int.natCast_mul, Int.natCast_pow",
            safe_defs.join(", ")
        ))
    };

    match just {
        Justification::Unproven => lines.push("sorry".to_string()),
        Justification::Eval => {
            let zero_vars = collect_implied_zero_vars(givens, preds);
            let mut nat_zero_vars: HashSet<&str> = HashSet::new();
            for (idx, vname) in zero_vars.iter().enumerate() {
                if matches!(ctx.vars.get(vname), Some(Type::Nat)) {
                    nat_zero_vars.insert(vname.as_str());
                    lines.push(format!(
                        "have h_efm_nat_zero_{} : {} = 0 := by omega",
                        idx, vname
                    ));
                    lines.push(format!("try simp only [h_efm_nat_zero_{}]", idx));
                }
            }
            let remaining_free_vars: HashSet<&str> = ctx
                .vars
                .keys()
                .map(|k| k.as_str())
                .filter(|k| !nat_zero_vars.contains(*k))
                .collect();
            let is_ground = !expr_has_free_var(goal, &remaining_free_vars);

            let mut fallback = Vec::new();
            for def_name in &wf_defs {
                fallback.push(format!("try rw [{}_def]; try simp", def_name));
            }
            if let Some(args) = &simp_args {
                fallback.push(format!("try simp only [{}] at *", args));
            }
            let clear_q = format_clear_quantified(emitted_quantified, &[]);
            if clear_q.is_empty() {
                fallback.push("first | done | decide | omega | grind".to_string());
            } else {
                fallback.push(format!(
                    "first | done | decide | omega | ({}grind)",
                    clear_q
                ));
            }

            if is_ground && (!wf_defs.is_empty() || simp_args.is_some()) {
                // Evaluate closed ground goals via Lean kernel `decide` first so
                // `simp` does not eagerly unfold large `def` trees and hit `maxRecDepth`.
                lines.push(format!("first | decide | ({})", fallback.join("; ")));
            } else {
                lines.extend(fallback);
            }
        }
        Justification::Linear => {
            let clear_q = format_clear_quantified(emitted_quantified, &[]);
            if clear_q.is_empty() {
                lines.push("first | omega | grind".to_string());
            } else {
                lines.push(format!("first | omega | ({}grind)", clear_q));
            }
        }
        Justification::Ring => {
            let zero_vars = collect_implied_zero_vars(givens, preds);
            for (idx, vname) in zero_vars.iter().enumerate() {
                let v_expr = Expr {
                    kind: ExprKind::Var(vname.clone()),
                    span: goal.span,
                };
                lines.push(format!(
                    "have h_efm_zero_{} : {} = (0 : Int) := by omega",
                    idx,
                    emit_int_expr(&v_expr, ctx)
                ));
                if matches!(ctx.vars.get(vname), Some(Type::Nat)) {
                    lines.push(format!(
                        "have h_efm_nat_zero_{} : {} = 0 := by omega",
                        idx, vname
                    ));
                    lines.push(format!("try simp only [h_efm_nat_zero_{}]", idx));
                }
            }
            if !safe_defs.is_empty() {
                let mut pos_idx = 0usize;
                for g in givens {
                    if matches!(g.ty, Type::Nat)
                        && preds
                            .iter()
                            .any(|p| crate::checker::expr_is_positive_nat_guard(p, &g.name))
                    {
                        lines.push(format!(
                            "obtain ⟨_efm_pos_{}, rfl⟩ : ∃ _efm_pos_{} : Nat, {} = _efm_pos_{} + 1 := Nat.exists_eq_succ_of_ne_zero (by omega)",
                            pos_idx, pos_idx, g.name, pos_idx
                        ));
                        lines.push("try simp only [Nat.add_sub_cancel] at *".to_string());
                        pos_idx += 1;
                    }
                }
            }
            if let Some(args) = &simp_args {
                lines.push(format!("try simp only [{}] at *", args));
            }
            for def_name in &wf_defs {
                lines.push(format!(
                    "try (rw [{}_def]; split <;> first | omega | (try simp only [Int.natCast_add, Int.natCast_mul, Int.natCast_pow]; grind))",
                    def_name
                ));
            }
            let clear_q = format_clear_quantified(emitted_quantified, &[]);
            if clear_q.is_empty() {
                lines.push("first | done | grind".to_string());
            } else {
                lines.push(format!("first | done | ({}grind)", clear_q));
            }
        }
        Justification::Sos(cert) => {
            if let ExprKind::Var(cname) = &cert.kind {
                let is_var_or_witness =
                    givens.iter().any(|g| g.name == *cname) || ctx.witnesses.contains_key(cname);
                if !is_var_or_witness && claim_lookup.contains_key(cname) {
                    let from_just = Justification::From(vec![(cname.clone(), cert.span)]);
                    lines.extend(emit_tactic(
                        &from_just,
                        goal,
                        &[],
                        ctx,
                        nonneg_vars,
                        givens,
                        preds,
                        claim_lookup,
                        emitted_quantified,
                    ));
                    return lines;
                }
            }
            let (gap, strict) = match &goal.kind {
                ExprKind::Binary {
                    op: BinaryOp::Ge,
                    left,
                    right,
                } => (
                    format!("({} - {})", emit_int_expr(left, ctx), emit_int_expr(right, ctx)),
                    false,
                ),
                ExprKind::Binary {
                    op: BinaryOp::Gt,
                    left,
                    right,
                } => (
                    format!("({} - {})", emit_int_expr(left, ctx), emit_int_expr(right, ctx)),
                    true,
                ),
                ExprKind::Binary {
                    op: BinaryOp::Le,
                    left,
                    right,
                } => (
                    format!("({} - {})", emit_int_expr(right, ctx), emit_int_expr(left, ctx)),
                    false,
                ),
                ExprKind::Binary {
                    op: BinaryOp::Lt,
                    left,
                    right,
                } => (
                    format!("({} - {})", emit_int_expr(right, ctx), emit_int_expr(left, ctx)),
                    true,
                ),
                _ => (emit_int_expr(goal, ctx), false),
            };
            let cert_str = emit_int_expr(cert, ctx);
            let one_expr = Expr {
                kind: ExprKind::IntLit(1),
                span: cert.span,
            };
            if strict && cone_guaranteed_pos(cert, &one_expr, nonneg_vars, givens, preds, ctx.defs) {
                let pos_proof =
                    emit_cone_pos_proof(cert, &one_expr, ctx, nonneg_vars, givens, preds);
                lines.push(format!(
                    "have h_sos_pos : (0 : Int) < {} := {}",
                    cert_str, pos_proof
                ));
            } else {
                let nonneg_proof = emit_sos_nonneg_proof(cert, ctx, nonneg_vars, givens, preds);
                lines.push(format!(
                    "have h_sos_nonneg : (0 : Int) ≤ {} := {}",
                    cert_str, nonneg_proof
                ));
            }
            let zero_vars = collect_implied_zero_vars(givens, preds);
            for (idx, vname) in zero_vars.iter().enumerate() {
                let v_expr = Expr {
                    kind: ExprKind::Var(vname.clone()),
                    span: cert.span,
                };
                lines.push(format!(
                    "have h_efm_zero_{} : {} = (0 : Int) := by omega",
                    idx,
                    emit_int_expr(&v_expr, ctx)
                ));
            }
            let mut unfold_prefix = String::new();
            if !safe_defs.is_empty() {
                let mut pos_idx = 0usize;
                for g in givens {
                    if matches!(g.ty, Type::Nat)
                        && preds
                            .iter()
                            .any(|p| crate::checker::expr_is_positive_nat_guard(p, &g.name))
                    {
                        unfold_prefix.push_str(&format!(
                            "obtain ⟨_efm_pos_{}, rfl⟩ : ∃ _efm_pos_{} : Nat, {} = _efm_pos_{} + 1 := Nat.exists_eq_succ_of_ne_zero (by omega); try simp only [Nat.add_sub_cancel] at *; ",
                            pos_idx, pos_idx, g.name, pos_idx
                        ));
                        pos_idx += 1;
                    }
                }
            }
            if let Some(args) = &simp_args {
                unfold_prefix.push_str(&format!("try simp only [{}] at *; ", args));
            }
            for def_name in &wf_defs {
                unfold_prefix.push_str(&format!(
                    "try (rw [{}_def]; split <;> first | omega | (try simp only [Int.natCast_add, Int.natCast_mul, Int.natCast_pow]; grind)); ",
                    def_name
                ));
            }
            let clear_q = format_clear_quantified(emitted_quantified, &[]);
            if unfold_prefix.is_empty() {
                lines.push(format!(
                    "have h_sos_id : {} = {} := by {}grind",
                    gap, cert_str, clear_q
                ));
            } else {
                lines.push(format!(
                    "have h_sos_id : {} = {} := by first | ({}grind) | ({}{}first | done | grind)",
                    gap, cert_str, clear_q, unfold_prefix, clear_q
                ));
            }
            lines.push("omega".to_string());
        }
        Justification::PosMul {
            multiplier,
            mult_claim,
            zero_claim,
            ..
        } => {
            let Some(mult_decl) = claim_lookup.get(mult_claim) else {
                lines.push("sorry".to_string());
                return lines;
            };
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
                    lines.push("sorry".to_string());
                    return lines;
                }
            };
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
                    lines.push("sorry".to_string());
                    return lines;
                }
            };

            let zero_setup = match zero_claim {
                Some((zero_claim_name, _)) => {
                    let Some(zero_decl) = claim_lookup.get(zero_claim_name) else {
                        lines.push("sorry".to_string());
                        return lines;
                    };
                    if zero_decl.extra_guards.is_empty() {
                        lines.push(format!("exact {}", zero_claim_name));
                        return lines;
                    }
                    let Some(zero_exprs) = extract_zero_conjuncts(&zero_decl.extra_guards) else {
                        lines.push("sorry".to_string());
                        return lines;
                    };
                    Some((zero_claim_name, zero_decl, zero_exprs))
                }
                None => None,
            };

            let zero_vars = collect_implied_zero_vars(givens, preds);
            for (idx, vname) in zero_vars.iter().enumerate() {
                let v_expr = Expr {
                    kind: ExprKind::Var(vname.clone()),
                    span: multiplier.span,
                };
                lines.push(format!(
                    "have h_efm_zero_{} : {} = (0 : Int) := by omega",
                    idx,
                    emit_int_expr(&v_expr, ctx)
                ));
            }

            let m_str = emit_int_expr(multiplier, ctx);
            let goal_gap_str = format!(
                "({} - {})",
                emit_int_expr(goal_lhs, ctx),
                emit_int_expr(goal_rhs, ctx)
            );
            let mult_gap_str = format!(
                "({} - {})",
                emit_int_expr(mult_lhs, ctx),
                emit_int_expr(mult_rhs, ctx)
            );

            let clear_q = format_clear_quantified(emitted_quantified, &[]);
            lines.push(format!(
                "have h_prod : (0 : Int) ≤ {} * {} := by",
                m_str, goal_gap_str
            ));
            lines.push(format!("  have h_mult := {}", mult_claim));
            let eq_tactic = if clear_q.is_empty() {
                "first | rfl | omega | grind".to_string()
            } else {
                format!("first | rfl | omega | ({}grind)", clear_q)
            };
            lines.push(format!(
                "  have h_eq : {} * {} = {} := by {}",
                m_str, goal_gap_str, mult_gap_str, eq_tactic
            ));
            lines.push("  omega".to_string());

            match zero_setup {
                Some((zero_claim_name, zero_decl, zero_exprs)) => {
                    for (j, ze) in zero_exprs.iter().enumerate() {
                        let cond = format!("({} = (0 : Int))", emit_int_expr(ze, ctx));
                        if j == 0 {
                            lines.push(format!("by_cases h_nz_0 : {}", cond));
                        } else {
                            let prev_indent = "  ".repeat(j - 1);
                            lines.push(format!("{}· by_cases h_nz_{} : {}", prev_indent, j, cond));
                        }
                    }

                    let leaf_indent = "  ".repeat(zero_exprs.len() - 1);
                    let args: Vec<&str> = zero_decl
                        .extra_guards
                        .iter()
                        .map(|_| "(by first | omega | grind)")
                        .collect();
                    lines.push(format!(
                        "{}· exact {} {}",
                        leaf_indent,
                        zero_claim_name,
                        args.join(" ")
                    ));

                    for (j, ze) in zero_exprs.iter().enumerate().rev() {
                        let bullet_indent = "  ".repeat(j);
                        let body_indent = format!("{}  ", bullet_indent);
                        let pos_proof =
                            emit_cone_pos_proof(multiplier, ze, ctx, nonneg_vars, givens, preds);
                        lines.push(format!(
                            "{}· have h_m_pos : (0 : Int) < {} := {}",
                            bullet_indent, m_str, pos_proof
                        ));
                        lines.push(format!(
                            "{}have h_cancel := efm_nonneg_of_pos_mul_nonneg {} {} h_m_pos h_prod",
                            body_indent, m_str, goal_gap_str
                        ));
                        lines.push(format!("{}omega", body_indent));
                    }
                }
                None => {
                    let one_expr = Expr {
                        kind: ExprKind::IntLit(1),
                        span: multiplier.span,
                    };
                    let pos_proof =
                        emit_cone_pos_proof(multiplier, &one_expr, ctx, nonneg_vars, givens, preds);
                    lines.push(format!("have h_m_pos : (0 : Int) < {} := {}", m_str, pos_proof));
                    lines.push(format!(
                        "have h_cancel := efm_nonneg_of_pos_mul_nonneg {} {} h_m_pos h_prod",
                        m_str, goal_gap_str
                    ));
                    lines.push("omega".to_string());
                }
            }
        }
        Justification::Witness(..) => lines.push("first | decide | grind".to_string()),
        Justification::Cases(refs) => {
            let mut case_lines = Vec::new();
            let mut level = 0usize;
            let mut valid_chain = !refs.is_empty();
            let mut closed_unconditionally = false;
            for (r, _) in refs {
                let Some(c) = claim_lookup.get(r) else {
                    valid_chain = false;
                    break;
                };
                if !c.givens.is_empty() || !c.assumes.is_empty() {
                    valid_chain = false;
                    break;
                }
                if c.extra_guards.is_empty() {
                    if level == 0 {
                        case_lines.push(format!("exact {}", r));
                    } else {
                        let prev_indent = "  ".repeat(level - 1);
                        case_lines.push(format!("{}· exact {}", prev_indent, r));
                    }
                    closed_unconditionally = true;
                    break;
                }
                let hyp_name = format!("h_case_{}", level);
                let (guard_prop, proj_args) =
                    render_case_guards_and_projs(&c.extra_guards, &hyp_name, ctx);
                if level == 0 {
                    case_lines.push(format!("by_cases {} : {}", hyp_name, guard_prop));
                } else {
                    let prev_indent = "  ".repeat(level - 1);
                    case_lines.push(format!(
                        "{}· by_cases {} : {}",
                        prev_indent, hyp_name, guard_prop
                    ));
                }
                let bullet_indent = "  ".repeat(level);
                case_lines.push(format!("{}· exact {} {}", bullet_indent, r, proj_args));
                level += 1;
            }
            if valid_chain && (closed_unconditionally || level > 0) {
                lines.extend(case_lines);
                if !closed_unconditionally {
                    let last_indent = "  ".repeat(level - 1);
                    lines.push(format!("{}· first | omega | grind", last_indent));
                }
            } else {
                lines.push("sorry".to_string());
            }
        }
        Justification::WlogOrder {
            vars,
            ordered_claim,
            ..
        } => {
            lines.extend(emit_wlog_order_tactic(
                vars,
                ordered_claim,
                goal,
                ctx,
                nonneg_vars,
                givens,
                preds,
                claim_lookup,
                emitted_quantified,
            ));
        }
        Justification::From(refs) => {
            let cited_names: Vec<&str> = refs
                .iter()
                .filter_map(|(cname, _)| claim_lookup.contains_key(cname).then_some(cname.as_str()))
                .collect();
            let clear_q = format_clear_quantified(emitted_quantified, &cited_names);
            let mut cited_terms: Vec<String> = Vec::new();
            let mut cited_owned_goals: Vec<Expr> = Vec::new();
            let mut cited_eq_terms: Vec<String> = Vec::new();
            for (cname, _) in refs {
                if let Some(c) = claim_lookup.get(cname) {
                    let term = format_from_claim_ref(c, givens, preds, &clear_q);
                    let inst_goal = crate::checker::instantiate_from_claim_goal(c, givens, preds)
                        .unwrap_or_else(|| c.goal.clone());
                    cited_terms.push(term.clone());
                    let is_eq_goal = matches!(
                        inst_goal.kind,
                        ExprKind::Binary {
                            op: BinaryOp::Eq,
                            ..
                        }
                    );
                    cited_owned_goals.push(inst_goal);
                    if crate::checker::resolve_from_claim_instantiation(c, givens, preds).is_some()
                        && is_eq_goal
                    {
                        cited_eq_terms.push(term);
                    }
                } else {
                    cited_terms.push(cname.clone());
                }
            }
            let cited_goals: Vec<&Expr> = cited_owned_goals.iter().collect();
            if cited_goals.len() == refs.len() && !cited_goals.is_empty() {
                if let Some(comb) = find_from_poly_combination(goal, &cited_goals, givens, preds) {
                    let mut sum_terms: Vec<String> = Vec::new();
                    for (idx, term) in comb.terms.iter().enumerate() {
                        let gap_str = format!(
                            "({} - {})",
                            emit_int_expr(term.lhs, ctx),
                            emit_int_expr(term.rhs, ctx)
                        );
                        let rel = if term.strict { "<" } else { "≤" };
                        let cref = &cited_terms[term.claim_idx];
                        lines.push(format!(
                            "have h_from_{} : (0 : Int) {} {} := by {}have h_ref := {}; first | omega | grind",
                            idx, rel, gap_str, clear_q, cref
                        ));
                        if term.weight == 1 {
                            sum_terms.push(gap_str);
                        } else {
                            sum_terms.push(format!("(({} : Int) * {})", term.weight, gap_str));
                        }
                    }
                    if comb.const_slack > 0 {
                        sum_terms.push(format!("({} : Int)", comb.const_slack));
                    }
                    let rhs_sum_str = if sum_terms.is_empty() {
                        "(0 : Int)".to_string()
                    } else {
                        sum_terms.join(" + ")
                    };
                    let goal_gap_str = format!(
                        "({} - {})",
                        emit_int_expr(comb.goal_lhs, ctx),
                        emit_int_expr(comb.goal_rhs, ctx)
                    );
                    let lhs_scaled_str = if comb.denom == 1 {
                        goal_gap_str
                    } else {
                        format!("(({} : Int) * {})", comb.denom, goal_gap_str)
                    };
                    let sum_rel = if comb.goal_strict { "<" } else { "≤" };
                    lines.push(format!(
                        "have h_from_sum : (0 : Int) {} {} := by omega",
                        sum_rel, rhs_sum_str
                    ));
                    lines.push(format!(
                        "have h_from_eq : {} = {} := by {}first | rfl | omega | grind",
                        lhs_scaled_str, rhs_sum_str, clear_q
                    ));
                    lines.push("omega".to_string());
                    return lines;
                }
            }
            let cited_pairs: Vec<(&str, &Expr)> = cited_terms
                .iter()
                .map(|s| s.as_str())
                .zip(cited_goals.iter().copied())
                .collect();
            let exact_branch = if let Some(conj_term) = build_conjunction_exact_term(goal, &cited_pairs) {
                format!("exact {}", conj_term)
            } else if cited_terms.len() == 1 {
                format!("exact {}", cited_terms[0])
            } else {
                format!("exact ⟨{}⟩", cited_terms.join(", "))
            };
            let mut branches: Vec<String> = vec![exact_branch, "omega".to_string()];
            if !cited_eq_terms.is_empty() {
                let rw_fwd: String = cited_eq_terms
                    .iter()
                    .map(|n| format!("try rw [{}]; ", n))
                    .collect();
                let rw_bwd: String = cited_eq_terms
                    .iter()
                    .map(|n| format!("try rw [← {}]; ", n))
                    .collect();
                branches.push(format!(
                    "({}{}first | assumption | rfl | omega | grind)",
                    clear_q, rw_fwd
                ));
                branches.push(format!(
                    "({}{}first | assumption | rfl | omega | grind)",
                    clear_q, rw_bwd
                ));
            }
            if clear_q.is_empty() {
                branches.push("grind".to_string());
            } else {
                branches.push(format!("({}grind)", clear_q));
            }
            lines.push(format!("first | {}", branches.join(" | ")));
        }
        Justification::Induction {
            var, base, step, ..
        } => {
            let mut unfold_prefix = String::new();
            if let Some(args) = &simp_args {
                unfold_prefix.push_str(&format!("try simp only [{}] at *; ", args));
            }
            for d in &wf_defs {
                unfold_prefix.push_str(&format!(
                    "try (rw [{}_def]; split <;> first | omega | (try simp only [Int.natCast_add, Int.natCast_mul, Int.natCast_pow]; grind)); ",
                    d
                ));
            }

            let ind_prop = emit_prop_expr(goal, ctx);
            lines.push(format!(
                "have _efm_ind_goal : ∀ ({} : Nat), {} := by",
                var, ind_prop
            ));
            lines.push("  intro _efm_n".to_string());
            lines.push("  induction _efm_n with".to_string());
            // Zero branch
            let clear_q = format_clear_quantified(emitted_quantified, &[]);
            let base_args = claim_lookup
                .get(base)
                .map(|b| {
                    let mut args = Vec::new();
                    let roles = crate::checker::classify_induction_claim_givens(b, var, givens)
                        .map(|(_, rs)| rs)
                        .unwrap_or_else(|_| vec![crate::checker::IndGivenRole::IndVar; b.givens.len()]);
                    for (g, role) in b.givens.iter().zip(roles.iter()) {
                        match role {
                            crate::checker::IndGivenRole::IndVar => args.push("0".to_string()),
                            crate::checker::IndGivenRole::OuterShadow(outer_ty) => {
                                if matches!((outer_ty, g.ty), (Type::Nat, Type::Int)) {
                                    args.push(format!("(({} : Nat) : Int)", g.name));
                                } else {
                                    args.push(g.name.clone());
                                }
                            }
                            crate::checker::IndGivenRole::UnusedInhabited => {
                                if matches!(g.ty, Type::Int) {
                                    args.push("(0 : Int)".to_string());
                                } else {
                                    args.push("0".to_string());
                                }
                            }
                        }
                        if g.guard.is_some() {
                            args.push(format!("(by {}first | rfl | omega | grind)", clear_q));
                        }
                    }
                    for _ in &b.extra_guards {
                        args.push(format!("(by {}first | rfl | omega | grind)", clear_q));
                    }
                    for _ in &b.assumes {
                        args.push(format!(
                            "(by {}{}first | rfl | decide | omega | grind)",
                            clear_q, unfold_prefix
                        ));
                    }
                    args
                })
                .unwrap_or_default();
            lines.push("  | zero =>".to_string());
            if base_args.is_empty() {
                lines.push(format!("    have _h_base := {}", base));
            } else {
                lines.push(format!(
                    "    have _h_base := {} {}",
                    base,
                    base_args.join(" ")
                ));
            }
            if let Some(args) = &simp_args {
                lines.push(format!("    try simp only [{}] at *", args));
            }
            lines.push(format!(
                "    first | exact _h_base | decide | omega | ({}grind)",
                clear_q
            ));

            // Succ branch
            let mut step_call_args = Vec::new();
            if let Some(st) = claim_lookup.get(step) {
                let (step_ind_binding, step_roles) =
                    crate::checker::classify_induction_claim_givens(st, var, givens).unwrap_or_else(
                        |_| {
                            (
                                st.givens.first(),
                                vec![crate::checker::IndGivenRole::IndVar; st.givens.len()],
                            )
                        },
                    );
                let step_var = step_ind_binding
                    .map(|g| g.name.as_str())
                    .unwrap_or(var.as_str());
                let step_guards: Vec<&Expr> = st
                    .givens
                    .iter()
                    .filter_map(|g| g.guard.as_ref())
                    .chain(st.extra_guards.iter())
                    .collect();
                let is_backward_step = !step_guards.is_empty()
                    && step_guards
                        .iter()
                        .all(|g| crate::checker::expr_is_positive_nat_guard(g, step_var));
                let mut ih_map = HashMap::new();
                let ih_target_expr = if is_backward_step {
                    Expr {
                        kind: ExprKind::Binary {
                            op: BinaryOp::Sub,
                            left: Box::new(Expr {
                                kind: ExprKind::Var(step_var.to_string()),
                                span: goal.span,
                            }),
                            right: Box::new(Expr {
                                kind: ExprKind::IntLit(1),
                                span: goal.span,
                            }),
                        },
                        span: goal.span,
                    }
                } else {
                    Expr {
                        kind: ExprKind::Var(step_var.to_string()),
                        span: goal.span,
                    }
                };
                ih_map.insert(var.clone(), ih_target_expr);
                let expected_ih = subst_exprs_in_expr(goal, &ih_map);
                let ih_idx = st
                    .assumes
                    .iter()
                    .position(|a| goals_algebraically_eq(&a.expr, &expected_ih))
                    .unwrap_or(0);

                let nat_arg = if is_backward_step {
                    "(k + 1)".to_string()
                } else {
                    "k".to_string()
                };
                if step_ind_binding.is_none() {
                    step_call_args.push(nat_arg.clone());
                }
                for (g, role) in st.givens.iter().zip(step_roles.iter()) {
                    match role {
                        crate::checker::IndGivenRole::IndVar => {
                            step_call_args.push(nat_arg.clone());
                        }
                        crate::checker::IndGivenRole::OuterShadow(outer_ty) => {
                            if matches!((outer_ty, g.ty), (Type::Nat, Type::Int)) {
                                step_call_args.push(format!("(({} : Nat) : Int)", g.name));
                            } else {
                                step_call_args.push(g.name.clone());
                            }
                        }
                        crate::checker::IndGivenRole::UnusedInhabited => {
                            if matches!(g.ty, Type::Int) {
                                step_call_args.push("(0 : Int)".to_string());
                            } else {
                                step_call_args.push("0".to_string());
                            }
                        }
                    }
                    if g.guard.is_some() {
                        step_call_args.push(format!("(by {}first | omega | grind)", clear_q));
                    }
                }
                for _ in &st.extra_guards {
                    step_call_args.push(format!("(by {}first | omega | grind)", clear_q));
                }
                for (idx, _) in st.assumes.iter().enumerate() {
                    if idx == ih_idx {
                        if is_backward_step {
                            step_call_args.push(format!(
                                "(by first | exact ih | (simp only [Nat.add_sub_cancel]; exact ih) | omega | ({}grind))",
                                clear_q
                            ));
                        } else {
                            step_call_args
                                .push(format!("(by first | exact ih | ({}grind))", clear_q));
                        }
                    } else {
                        step_call_args.push(format!(
                            "(by {}{}first | done | rfl | omega | grind)",
                            clear_q, unfold_prefix
                        ));
                    }
                }
            }
            lines.push("  | succ k ih =>".to_string());
            if step_call_args.is_empty() {
                lines.push(format!("    have _h_step := {} k ih", step));
            } else {
                lines.push(format!(
                    "    have _h_step := {} {}",
                    step,
                    step_call_args.join(" ")
                ));
            }
            lines.push(format!(
                "    first | exact _h_step | omega | ({}grind)",
                clear_q
            ));
            lines.push(format!("exact _efm_ind_goal {}", var));
        }
    }
    lines
}

pub fn emit_lean(module: &Module) -> String {
    let mut defs: HashMap<String, &DefDecl> = HashMap::new();
    let mut structural_defs: HashMap<String, (String, Expr, Expr)> = HashMap::new();
    let mut simp_safe_defs: HashSet<String> = HashSet::new();
    let mut witnesses: HashMap<String, &WitnessDecl> = HashMap::new();
    for item in &module.items {
        match item {
            Item::Def(d) => {
                defs.insert(d.name.clone(), d);
                if let Some(st) = try_extract_structural_nat_def(d) {
                    simp_safe_defs.insert(d.name.clone());
                    structural_defs.insert(d.name.clone(), st);
                } else if !expr_calls_fn(&d.body, &d.name) {
                    simp_safe_defs.insert(d.name.clone());
                }
            }
            Item::Witness(w) => {
                witnesses.insert(w.name.clone(), w);
            }
            Item::Theorem(_) => {}
        }
    }

    let mut out = String::new();
    out.push_str("-- Auto-generated by `efmc emit-lean` (English for Machines v0.4.0)\n");
    out.push_str("set_option linter.unusedSimpArgs false\n");
    out.push_str("set_option maxHeartbeats 2000000\n");
    out.push_str(&format!("namespace {}\n\n", module.name));
    out.push_str(concat!(
        "def efmLen (xs : List Int) : Nat := xs.length\n",
        "def efmSumList (xs : List Int) : Int := xs.foldl (· + ·) 0\n",
        "def efmMinElem : List Int → Int\n",
        "  | [] => 0\n",
        "  | x :: xs => xs.foldl min x\n",
        "def efmMaxElem : List Int → Int\n",
        "  | [] => 0\n",
        "  | x :: xs => xs.foldl max x\n",
        "def efmNth (xs : List Int) (idx : Int) : Int :=\n",
        "  if idx < 0 then 0 else xs.getD idx.toNat 0\n",
        "def efmDotList (xs ys : List Int) : Int :=\n",
        "  (List.zipWith (· * ·) xs ys).foldl (· + ·) 0\n",
        "def efmMulList (xs ys : List Int) : List Int :=\n",
        "  List.zipWith (· * ·) xs ys\n",
        "def efmScaleList (k : Int) (xs : List Int) : List Int :=\n",
        "  xs.map (fun x => k * x)\n",
        "def efmAllLeList (xs ys : List Int) : Bool :=\n",
        "  decide (xs.length = ys.length) && (List.zipWith (fun a b => decide (a ≤ b)) xs ys).all id\n",
        "def efmInRange (xs : List Int) (lo hi : Int) : Bool := xs.all (fun x => decide (lo ≤ x ∧ x ≤ hi))\n",
        "def efmStrictlyInc : List Int → Bool\n",
        "  | [] => true\n",
        "  | [_] => true\n",
        "  | a :: b :: rest => decide (a < b) && efmStrictlyInc (b :: rest)\n",
        "def efmPairSums : List Int → List Int\n",
        "  | [] => []\n",
        "  | x :: xs => (x + x) :: (xs.map (fun y => x + y)) ++ efmPairSums xs\n",
        "def efmAllDistinct : List Int → Bool\n",
        "  | [] => true\n",
        "  | x :: xs => (!xs.contains x) && efmAllDistinct xs\n",
        "def efmIsSidon (xs : List Int) : Bool := efmStrictlyInc xs && efmAllDistinct (efmPairSums xs)\n",
        "def efmIsSumFree (xs : List Int) : Bool := efmStrictlyInc xs && xs.all (fun a => xs.all (fun b => !xs.contains (a + b)))\n",
        "\n",
        "theorem efm_sq_nonneg (x : Int) : (0 : Int) ≤ x * x := by\n",
        "  by_cases h : 0 ≤ x\n",
        "  · exact Int.mul_nonneg h h\n",
        "  · have hneg : 0 ≤ -x := by omega\n",
        "    have hmul : 0 ≤ (-x) * (-x) := Int.mul_nonneg hneg hneg\n",
        "    have heq : (-x) * (-x) = x * x := by grind\n",
        "    omega\n",
        "\n",
        "theorem efm_even_pow_nonneg (x : Int) : ∀ (k : Nat), (0 : Int) ≤ x ^ (2 * k)\n",
        "  | 0 => by simp\n",
        "  | k + 1 => by\n",
        "    have hstep : x ^ (2 * (k + 1)) = (x ^ (2 * k)) * (x * x) := by grind\n",
        "    rw [hstep]\n",
        "    exact Int.mul_nonneg (efm_even_pow_nonneg x k) (efm_sq_nonneg x)\n",
        "\n",
        "theorem efm_pow_nonneg (x : Int) (k : Nat) (hx : 0 ≤ x) : (0 : Int) ≤ x ^ k := by\n",
        "  induction k with\n",
        "  | zero => simp\n",
        "  | succ n ih =>\n",
        "    have hpow : x ^ (n + 1) = x ^ n * x := by grind\n",
        "    rw [hpow]\n",
        "    exact Int.mul_nonneg ih hx\n",
        "\n",
        "theorem efm_add_pos_left (a b : Int) (ha : 0 < a) (hb : 0 ≤ b) : (0 : Int) < a + b := by omega\n",
        "theorem efm_add_pos_right (a b : Int) (ha : 0 ≤ a) (hb : 0 < b) : (0 : Int) < a + b := by omega\n",
        "\n",
        "theorem efm_sq_pos (x : Int) (hx : x ≠ 0) : (0 : Int) < x * x := by\n",
        "  by_cases h : 0 < x\n",
        "  · exact Int.mul_pos h h\n",
        "  · have hneg : 0 < -x := by omega\n",
        "    have hmul : 0 < (-x) * (-x) := Int.mul_pos hneg hneg\n",
        "    have heq : (-x) * (-x) = x * x := by grind\n",
        "    omega\n",
        "\n",
        "theorem efm_even_pow_pos (x : Int) (hx : x ≠ 0) : ∀ (k : Nat), (0 : Int) < x ^ (2 * (k + 1))\n",
        "  | 0 => by\n",
        "    have hsq : x ^ (2 * (0 + 1)) = x * x := by grind\n",
        "    rw [hsq]\n",
        "    exact efm_sq_pos x hx\n",
        "  | k + 1 => by\n",
        "    have hstep : x ^ (2 * ((k + 1) + 1)) = (x ^ (2 * (k + 1))) * (x * x) := by grind\n",
        "    rw [hstep]\n",
        "    exact Int.mul_pos (efm_even_pow_pos x hx k) (efm_sq_pos x hx)\n",
        "\n",
        "theorem efm_pow_pos (x : Int) (k : Nat) (hx : 0 < x) : (0 : Int) < x ^ k := by\n",
        "  induction k with\n",
        "  | zero => simp\n",
        "  | succ n ih =>\n",
        "    have hpow : x ^ (n + 1) = x ^ n * x := by grind\n",
        "    rw [hpow]\n",
        "    exact Int.mul_pos ih hx\n",
        "\n",
        "theorem efm_nonneg_of_pos_mul_nonneg (m d : Int) (hm : 0 < m) (hmd : 0 ≤ m * d) : 0 ≤ d := by\n",
        "  by_cases hd : 0 ≤ d\n",
        "  · exact hd\n",
        "  · have hneg : d < 0 := by omega\n",
        "    have hmul : m * d < 0 := Int.mul_neg_of_pos_of_neg hm hneg\n",
        "    omega\n\n",
    ));

    for item in &module.items {
        match item {
            Item::Def(d) => {
                if let Some((param_name, zero_expr, succ_expr)) = structural_defs.get(&d.name) {
                    let mut zvars = BTreeMap::new();
                    zvars.insert(param_name.clone(), Type::Nat);
                    let zctx = TypeCtx {
                        vars: zvars,
                        defs: &defs,
                        witnesses: &witnesses,
                        simp_safe_defs: &simp_safe_defs,
                    };
                    let mut svars = BTreeMap::new();
                    svars.insert(param_name.clone(), Type::Nat);
                    svars.insert("_efm_pred".to_string(), Type::Nat);
                    let sctx = TypeCtx {
                        vars: svars,
                        defs: &defs,
                        witnesses: &witnesses,
                        simp_safe_defs: &simp_safe_defs,
                    };
                    let zero_str = match d.ret_ty {
                        Type::Nat => emit_nat_expr(zero_expr, &zctx),
                        Type::Int => emit_int_expr(zero_expr, &zctx),
                        _ => emit_native_expr(zero_expr, &zctx),
                    };
                    let succ_str = match d.ret_ty {
                        Type::Nat => emit_nat_expr(succ_expr, &sctx),
                        Type::Int => emit_int_expr(succ_expr, &sctx),
                        _ => emit_native_expr(succ_expr, &sctx),
                    };
                    out.push_str(&format!(
                        "def {} : Nat → {}\n  | 0 => {}\n  | _efm_pred + 1 =>\n    let {} : Nat := _efm_pred + 1\n    {}\n\n",
                        d.name,
                        emit_type(d.ret_ty),
                        zero_str,
                        param_name,
                        succ_str
                    ));
                } else {
                    let mut vars = BTreeMap::new();
                    let mut params = Vec::new();
                    for (n, ty, _) in &d.params {
                        vars.insert(n.clone(), *ty);
                        params.push(format!("({} : {})", n, emit_type(*ty)));
                    }
                    let ctx = TypeCtx {
                        vars,
                        defs: &defs,
                        witnesses: &witnesses,
                        simp_safe_defs: &simp_safe_defs,
                    };
                    let body_str = match d.ret_ty {
                        Type::Nat => emit_nat_expr(&d.body, &ctx),
                        Type::Int => emit_int_expr(&d.body, &ctx),
                        _ => emit_native_expr(&d.body, &ctx),
                    };
                    out.push_str(&format!(
                        "def {} {} : {} :=\n  {}\n\n",
                        d.name,
                        params.join(" "),
                        emit_type(d.ret_ty),
                        body_str
                    ));
                    let param_names: Vec<String> =
                        d.params.iter().map(|(n, _, _)| n.clone()).collect();
                    out.push_str(&format!(
                        "theorem {}_def {} : {} {} = {} := by\n  conv => lhs; unfold {}\n\n",
                        d.name,
                        params.join(" "),
                        d.name,
                        param_names.join(" "),
                        body_str,
                        d.name
                    ));
                }
            }
            Item::Witness(w) => {
                let ctx = TypeCtx {
                    vars: BTreeMap::new(),
                    defs: &defs,
                    witnesses: &witnesses,
                    simp_safe_defs: &simp_safe_defs,
                };
                let val_str = match w.ty {
                    Type::Nat => emit_nat_expr(&w.value, &ctx),
                    Type::Int => emit_int_expr(&w.value, &ctx),
                    _ => emit_native_expr(&w.value, &ctx),
                };
                let attr = if matches!(w.ty, Type::Nat | Type::Int | Type::Bool) {
                    "@[reducible, simp] "
                } else {
                    ""
                };
                out.push_str(&format!(
                    "{}def {} : {} := {}\n\n",
                    attr,
                    w.name,
                    emit_type(w.ty),
                    val_str
                ));
            }
            Item::Theorem(t) => {
                let mut vars = BTreeMap::new();
                for g in &t.givens {
                    vars.insert(g.name.clone(), g.ty);
                }
                let thm_ctx = TypeCtx {
                    vars: vars.clone(),
                    defs: &defs,
                    witnesses: &witnesses,
                    simp_safe_defs: &simp_safe_defs,
                };
                let (thm_givens, thm_preds) = crate::checker::build_active_scope(
                    &[],
                    &[],
                    &[],
                    &t.givens,
                    &t.extra_guards,
                    &t.assumes,
                );
                let nonneg_vars = collect_nonneg_vars(&thm_givens, &thm_preds);

                let mut binders: Vec<String> = Vec::new();
                for g in &t.givens {
                    binders.push(format!("({} : {})", g.name, emit_type(g.ty)));
                    if let Some(guard) = &g.guard {
                        binders.push(format!("(h_{} : {})", g.name, emit_prop_expr(guard, &thm_ctx)));
                    }
                }
                for (i, eg) in t.extra_guards.iter().enumerate() {
                    binders.push(format!("(hw_{} : {})", i + 1, emit_prop_expr(eg, &thm_ctx)));
                }
                for a in &t.assumes {
                    binders.push(format!("({} : {})", a.label, emit_prop_expr(&a.expr, &thm_ctx)));
                }

                let binder_str = if binders.is_empty() {
                    String::new()
                } else {
                    format!(" {}", binders.join(" "))
                };

                out.push_str(&format!(
                    "theorem {}{} :\n  {} := by\n",
                    t.name,
                    binder_str,
                    emit_prop_expr(&t.goal, &thm_ctx)
                ));

                let mut claim_lookup = HashMap::new();
                for c in &t.claims {
                    claim_lookup.insert(c.name.clone(), c);
                }
                let mut emitted_quantified: Vec<String> = Vec::new();
                let induction_step_target: Option<(String, String)> = match &t.conclude {
                    Justification::Induction { var, step, .. } => Some((step.clone(), var.clone())),
                    _ => None,
                };

                for c in &t.claims {
                    let mut c_vars = vars.clone();
                    for g in &c.givens {
                        c_vars.insert(g.name.clone(), g.ty);
                    }
                    let c_ctx = TypeCtx {
                        vars: c_vars,
                        defs: &defs,
                        witnesses: &witnesses,
                        simp_safe_defs: &simp_safe_defs,
                    };
                    let (active_givens, active_preds) = crate::checker::build_active_scope(
                        &t.givens,
                        &t.extra_guards,
                        &t.assumes,
                        &c.givens,
                        &c.extra_guards,
                        &c.assumes,
                    );
                    let c_nonneg = collect_nonneg_vars(&active_givens, &active_preds);

                    let mut cbinders = Vec::new();
                    let mut intro_names = Vec::new();
                    if let Some((step_name, ind_var)) = &induction_step_target {
                        if c.name == *step_name {
                            let has_ind_var = crate::checker::classify_induction_claim_givens(
                                c,
                                ind_var,
                                &t.givens,
                            )
                            .map(|(iv, _)| iv.is_some())
                            .unwrap_or(!c.givens.is_empty());
                            if !has_ind_var {
                                cbinders.push(format!("({} : Nat)", ind_var));
                                intro_names.push(ind_var.clone());
                            }
                        }
                    }
                    for g in &c.givens {
                        cbinders.push(format!("({} : {})", g.name, emit_type(g.ty)));
                        intro_names.push(g.name.clone());
                        if let Some(guard) = &g.guard {
                            let hname = format!("hc_{}", g.name);
                            cbinders.push(format!("({} : {})", hname, emit_prop_expr(guard, &c_ctx)));
                            intro_names.push(hname);
                        }
                    }
                    for (i, eg) in c.extra_guards.iter().enumerate() {
                        let hname = format!("hcw_{}", i + 1);
                        cbinders.push(format!("({} : {})", hname, emit_prop_expr(eg, &c_ctx)));
                        intro_names.push(hname);
                    }
                    for a in &c.assumes {
                        cbinders.push(format!("({} : {})", a.label, emit_prop_expr(&a.expr, &c_ctx)));
                        intro_names.push(a.label.clone());
                    }
                    let ctype = if cbinders.is_empty() {
                        emit_prop_expr(&c.goal, &c_ctx)
                    } else {
                        format!("∀ {}, {}", cbinders.join(" "), emit_prop_expr(&c.goal, &c_ctx))
                    };
                    out.push_str(&format!("  have {} : {} := by\n", c.name, ctype));
                    for line in emit_tactic(
                        &c.justification,
                        &c.goal,
                        &intro_names,
                        &c_ctx,
                        &c_nonneg,
                        &active_givens,
                        &active_preds,
                        &claim_lookup,
                        &emitted_quantified,
                    ) {
                        out.push_str(&format!("    {}\n", line));
                    }
                    if !cbinders.is_empty() {
                        emitted_quantified.push(c.name.clone());
                    }
                }

                for line in emit_tactic(
                    &t.conclude,
                    &t.goal,
                    &[],
                    &thm_ctx,
                    &nonneg_vars,
                    &thm_givens,
                    &thm_preds,
                    &claim_lookup,
                    &emitted_quantified,
                ) {
                    out.push_str(&format!("  {}\n", line));
                }
                out.push_str(&format!("\n#print axioms {}\n\n", t.name));
            }
        }
    }

    out.push_str(&format!("end {}\n", module.name));
    out
}
