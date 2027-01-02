use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::ast::*;
use crate::eval::infer_finite_domain;
use crate::span::{Diagnostic, Span};

pub type Monomial = BTreeMap<String, u32>;
pub type Poly = BTreeMap<Monomial, i128>;

fn is_call_atom(name: &str) -> bool {
    name.contains('(')
}

fn mono_key(m: &Monomial) -> (usize, u32, u32) {
    let max_call_len = m
        .keys()
        .filter(|k| is_call_atom(k))
        .map(|k| k.len())
        .max()
        .unwrap_or(0);
    let call_deg: u32 = m
        .iter()
        .filter(|(k, _)| is_call_atom(k))
        .map(|(_, &e)| e)
        .sum();
    let total_deg: u32 = m.values().sum();
    (max_call_len, call_deg, total_deg)
}

fn cmp_monomial_desc(a: &Monomial, b: &Monomial) -> Ordering {
    let ka = mono_key(a);
    let kb = mono_key(b);
    kb.cmp(&ka).then_with(|| b.cmp(a))
}

pub fn max_degree(p: &Poly) -> u32 {
    p.keys().map(|m| m.values().sum::<u32>()).max().unwrap_or(0)
}

pub fn format_monomial(m: &Monomial) -> String {
    if m.is_empty() {
        return "1".to_string();
    }
    let mut parts = Vec::with_capacity(m.len());
    for (var, &exp) in m {
        if exp == 1 {
            parts.push(var.clone());
        } else {
            parts.push(format!("{}^{}", var, exp));
        }
    }
    parts.join("*")
}

pub fn format_poly(p: &Poly) -> String {
    if p.is_empty() {
        return "0".to_string();
    }
    let mut terms: Vec<(&Monomial, &i128)> = p.iter().collect();
    terms.sort_by(|(ma, _), (mb, _)| cmp_monomial_desc(ma, mb));

    let mut out = String::new();
    for (idx, (mono, &coeff)) in terms.into_iter().enumerate() {
        let sign = if coeff < 0 { "-" } else { "+" };
        let abs_c = coeff.unsigned_abs();
        let body = if mono.is_empty() {
            abs_c.to_string()
        } else if abs_c == 1 {
            format_monomial(mono)
        } else {
            format!("{}*{}", abs_c, format_monomial(mono))
        };

        if idx == 0 {
            if coeff < 0 {
                out.push('-');
            }
            out.push_str(&body);
        } else {
            out.push(' ');
            out.push_str(sign);
            out.push(' ');
            out.push_str(&body);
        }
    }
    out
}

pub fn poly_const(c: i128) -> Poly {
    let mut p = Poly::new();
    if c != 0 {
        p.insert(Monomial::new(), c);
    }
    p
}

pub fn poly_var(name: &str) -> Poly {
    let mut m = Monomial::new();
    m.insert(name.to_string(), 1);
    let mut p = Poly::new();
    p.insert(m, 1);
    p
}

pub fn poly_add(a: &Poly, b: &Poly) -> Result<Poly, String> {
    let mut out = a.clone();
    for (m, &c) in b {
        let entry = out.entry(m.clone()).or_insert(0);
        *entry = entry
            .checked_add(c)
            .ok_or_else(|| "polynomial coefficient overflow".to_string())?;
        if *entry == 0 {
            out.remove(m);
        }
    }
    Ok(out)
}

pub fn poly_neg(a: &Poly) -> Result<Poly, String> {
    let mut out = Poly::new();
    for (m, &c) in a {
        out.insert(
            m.clone(),
            c.checked_neg()
                .ok_or_else(|| "polynomial coefficient overflow".to_string())?,
        );
    }
    Ok(out)
}

pub fn poly_sub(a: &Poly, b: &Poly) -> Result<Poly, String> {
    poly_add(a, &poly_neg(b)?)
}

pub fn poly_scale(a: &Poly, k: i128) -> Result<Poly, String> {
    if k == 0 {
        return Ok(Poly::new());
    }
    let mut out = Poly::new();
    for (m, &c) in a {
        let v = c
            .checked_mul(k)
            .ok_or_else(|| "polynomial coefficient overflow".to_string())?;
        if v != 0 {
            out.insert(m.clone(), v);
        }
    }
    Ok(out)
}

fn mono_mul(a: &Monomial, b: &Monomial) -> Monomial {
    let mut out = a.clone();
    for (v, &e) in b {
        *out.entry(v.clone()).or_insert(0) += e;
    }
    out
}

pub fn poly_mul(a: &Poly, b: &Poly) -> Result<Poly, String> {
    let mut out = Poly::new();
    for (ma, &ca) in a {
        for (mb, &cb) in b {
            let m = mono_mul(ma, mb);
            let prod = ca
                .checked_mul(cb)
                .ok_or_else(|| "polynomial coefficient overflow".to_string())?;
            let entry = out.entry(m.clone()).or_insert(0);
            *entry = entry
                .checked_add(prod)
                .ok_or_else(|| "polynomial coefficient overflow".to_string())?;
            if *entry == 0 {
                out.remove(&m);
            }
        }
    }
    Ok(out)
}

pub fn poly_pow(base: &Poly, exp: u32) -> Result<Poly, String> {
    if exp > 12 {
        return Err("exponent exceeds symbolic polynomial limit (12)".to_string());
    }
    let mut acc = poly_const(1);
    let mut cur = base.clone();
    let mut e = exp;
    while e > 0 {
        if e & 1 == 1 {
            acc = poly_mul(&acc, &cur)?;
        }
        e >>= 1;
        if e > 0 {
            cur = poly_mul(&cur, &cur)?;
        }
    }
    Ok(acc)
}

pub fn eval_const_int(expr: &Expr) -> Option<i128> {
    match &expr.kind {
        ExprKind::IntLit(v) => Some(*v),
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr,
        } => eval_const_int(expr)?.checked_neg(),
        ExprKind::Binary { op, left, right } => {
            let l = eval_const_int(left)?;
            let r = eval_const_int(right)?;
            match op {
                BinaryOp::Add => l.checked_add(r),
                BinaryOp::Sub => l.checked_sub(r),
                BinaryOp::Mul => l.checked_mul(r),
                BinaryOp::Pow => {
                    if r < 0 {
                        None
                    } else {
                        let u = u32::try_from(r).ok()?;
                        l.checked_pow(u)
                    }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

pub fn expr_is_syntactically_linear(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::IntLit(_) | ExprKind::Var(_) => true,
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr,
        } => expr_is_syntactically_linear(expr),
        ExprKind::Binary {
            op: BinaryOp::Add | BinaryOp::Sub,
            left,
            right,
        } => expr_is_syntactically_linear(left) && expr_is_syntactically_linear(right),
        ExprKind::Binary {
            op: BinaryOp::Mul,
            left,
            right,
        } => {
            (eval_const_int(left).is_some() && expr_is_syntactically_linear(right))
                || (eval_const_int(right).is_some() && expr_is_syntactically_linear(left))
        }
        _ => false,
    }
}

pub fn linear_needs_omega_in_lean(expr: &Expr, nonneg_vars: &BTreeSet<String>) -> bool {
    match &expr.kind {
        ExprKind::IntLit(v) => *v < 0,
        ExprKind::Var(name) => !nonneg_vars.contains(name),
        ExprKind::Unary { .. } => true,
        ExprKind::Binary {
            op: BinaryOp::Sub, ..
        } => true,
        ExprKind::Binary { left, right, .. } => {
            linear_needs_omega_in_lean(left, nonneg_vars)
                || linear_needs_omega_in_lean(right, nonneg_vars)
        }
        _ => true,
    }
}

pub fn expr_to_poly_with_zeros(
    expr: &Expr,
    zero_vars: &BTreeSet<String>,
) -> Result<Poly, String> {
    match &expr.kind {
        ExprKind::IntLit(v) => Ok(poly_const(*v)),
        ExprKind::Var(name) => {
            if zero_vars.contains(name) {
                Ok(poly_const(0))
            } else {
                Ok(poly_var(name))
            }
        }
        ExprKind::Call { name, args, .. } => {
            let mut norm_args = Vec::with_capacity(args.len());
            for a in args {
                let s = expr_to_poly_with_zeros(a, zero_vars)
                    .map(|p| format_poly(&p))
                    .unwrap_or_else(|_| a.canonical_text());
                norm_args.push(s);
            }
            let atom = format!("{}({})", name, norm_args.join(", "));
            Ok(poly_var(&atom))
        }
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr,
        } => poly_neg(&expr_to_poly_with_zeros(expr, zero_vars)?),
        ExprKind::Binary { op, left, right } => match op {
            BinaryOp::Add => poly_add(
                &expr_to_poly_with_zeros(left, zero_vars)?,
                &expr_to_poly_with_zeros(right, zero_vars)?,
            ),
            BinaryOp::Sub => poly_sub(
                &expr_to_poly_with_zeros(left, zero_vars)?,
                &expr_to_poly_with_zeros(right, zero_vars)?,
            ),
            BinaryOp::Mul => poly_mul(
                &expr_to_poly_with_zeros(left, zero_vars)?,
                &expr_to_poly_with_zeros(right, zero_vars)?,
            ),
            BinaryOp::Pow => {
                let k = eval_const_int(right).ok_or_else(|| {
                    "symbolic polynomial exponent must be a constant integer".to_string()
                })?;
                if k < 0 {
                    return Err("negative exponents are not supported in polynomials".to_string());
                }
                let u = u32::try_from(k).map_err(|_| "exponent too large".to_string())?;
                poly_pow(&expr_to_poly_with_zeros(left, zero_vars)?, u)
            }
            _ => Err(format!(
                "operator `{}` is not a ring operation",
                op.symbol()
            )),
        },
        _ => Err("expression is outside the integer polynomial ring".to_string()),
    }
}

pub fn expr_to_poly(expr: &Expr) -> Result<Poly, String> {
    let empty = BTreeSet::new();
    expr_to_poly_with_zeros(expr, &empty)
}

fn mono_div(num: &Monomial, den: &Monomial) -> Option<Monomial> {
    let mut rem = num.clone();
    for (v, &e_den) in den {
        let e_num = rem.get(v).copied().unwrap_or(0);
        if e_num < e_den {
            return None;
        }
        if e_num == e_den {
            rem.remove(v);
        } else {
            rem.insert(v.clone(), e_num - e_den);
        }
    }
    Some(rem)
}

fn poly_mul_mono(p: &Poly, m: &Monomial, scale: i128) -> Result<Poly, String> {
    if scale == 0 {
        return Ok(Poly::new());
    }
    let mut out = Poly::new();
    for (pm, &pc) in p {
        let val = pc
            .checked_mul(scale)
            .ok_or_else(|| "polynomial reduction overflow".to_string())?;
        if val != 0 {
            out.insert(mono_mul(pm, m), val);
        }
    }
    Ok(out)
}

fn lead_term(p: &Poly) -> Option<(Monomial, i128)> {
    p.iter()
        .min_by(|(ma, _), (mb, _)| cmp_monomial_desc(ma, mb))
        .map(|(m, &c)| (m.clone(), c))
}

pub struct EqRule {
    pub poly: Poly,
    pub forced_lead: Option<(Monomial, i128)>,
}

fn normalize_eq_linear_rule(mut p: Poly) -> Option<(Poly, Monomial, i128)> {
    let (lm, lc) = lead_term(&p)?;
    if lm.is_empty() {
        return None;
    }
    if lc < 0 {
        p = poly_neg(&p).ok()?;
    }
    let mut g = 0i128;
    for &c in p.values() {
        g = gcd_i128(g, c);
    }
    if g > 1 {
        for c in p.values_mut() {
            *c /= g;
        }
    }
    let (lm2, lc2) = lead_term(&p)?;
    Some((p, lm2, lc2))
}

fn interreduce_linear_basis(mut polys: Vec<Poly>) -> Vec<(Poly, Monomial, i128)> {
    // Exact integer Gaussian elimination on degree-1 equalities so chains like
    // `pt - qt == 0` and `qt - 1 == 0` derive `pt - 1 == 0` (distinct leading monomials).
    let mut basis: Vec<(Poly, Monomial, i128)> = Vec::new();
    for mut p in polys.drain(..) {
        for _ in 0..64 {
            let Some((lm, lc)) = lead_term(&p) else {
                break;
            };
            if lm.is_empty() {
                p.clear();
                break;
            }
            if let Some((bp, _, blc)) = basis.iter().find(|(_, blm, _)| *blm == lm) {
                let g = gcd_i128(lc, *blc);
                let s_p = *blc / g;
                let s_b = lc / g;
                match (poly_scale(&p, s_p), poly_scale(bp, s_b)) {
                    (Ok(sp), Ok(sb)) => match poly_sub(&sp, &sb) {
                        Ok(next) => p = next,
                        Err(_) => break,
                    },
                    _ => break,
                }
            } else {
                break;
            }
        }
        if let Some(norm) = normalize_eq_linear_rule(p) {
            basis.push(norm);
        }
    }
    basis
}

pub fn reduce_poly_modulo(mut target: Poly, eqs: &[EqRule], preserve_sign: bool) -> Poly {
    let mut normalized_eqs: Vec<(Poly, Monomial, i128)> = Vec::new();
    let mut linear_polys: Vec<Poly> = Vec::new();
    for rule in eqs {
        if rule.forced_lead.is_none() && max_degree(&rule.poly) <= 1 {
            linear_polys.push(rule.poly.clone());
            continue;
        }
        let Some((lm, lc)) = (match &rule.forced_lead {
            Some((m, c)) => Some((m.clone(), *c)),
            None => lead_term(&rule.poly),
        }) else {
            continue;
        };
        if lc < 0 {
            if let Ok(negated) = poly_neg(&rule.poly) {
                normalized_eqs.push((negated, lm, -lc));
            }
        } else {
            normalized_eqs.push((rule.poly.clone(), lm, lc));
        }
    }
    if !linear_polys.is_empty() {
        normalized_eqs.extend(interreduce_linear_basis(linear_polys));
    }

    for _ in 0..128 {
        if target.is_empty() {
            break;
        }
        let mut terms: Vec<(Monomial, i128)> =
            target.iter().map(|(m, &c)| (m.clone(), c)).collect();
        terms.sort_by(|(ma, _), (mb, _)| cmp_monomial_desc(ma, mb));

        let mut reduced = false;
        'outer: for (tm, tc) in terms {
            for (eq_p, lm, lc) in &normalized_eqs {
                if let Some(quot) = mono_div(&tm, lm) {
                    if tc % *lc == 0 {
                        let factor = tc / *lc;
                        if let Ok(sub) = poly_mul_mono(eq_p, &quot, factor) {
                            if let Ok(next) = poly_sub(&target, &sub) {
                                target = next;
                                reduced = true;
                                break 'outer;
                            }
                        }
                    } else if !preserve_sign || *lc > 0 {
                        if let (Ok(scaled_t), Ok(sub)) =
                            (poly_scale(&target, *lc), poly_mul_mono(eq_p, &quot, tc))
                        {
                            if let Ok(next) = poly_sub(&scaled_t, &sub) {
                                target = next;
                                reduced = true;
                                break 'outer;
                            }
                        }
                    }
                }
            }
        }
        if !reduced {
            break;
        }
    }
    target
}

fn single_atom_term(p: &Poly) -> Option<(String, i128)> {
    if p.len() != 1 {
        return None;
    }
    let (m, &c) = p.iter().next()?;
    if m.len() == 1 {
        let (name, &exp) = m.iter().next()?;
        if exp == 1 && c != 0 {
            return Some((name.clone(), c));
        }
    }
    None
}

fn poly_mentions_var(p: &Poly, name: &str) -> bool {
    p.keys().any(|m| m.contains_key(name))
}

pub fn collect_equality_polys_with_zeros(
    preds: &[&Expr],
    zero_vars: &BTreeSet<String>,
) -> Vec<EqRule> {
    let mut eqs = Vec::new();
    fn visit(e: &Expr, zero_vars: &BTreeSet<String>, eqs: &mut Vec<EqRule>) {
        match &e.kind {
            ExprKind::Binary {
                op: BinaryOp::And,
                left,
                right,
            } => {
                visit(left, zero_vars, eqs);
                visit(right, zero_vars, eqs);
            }
            ExprKind::Binary {
                op: BinaryOp::Eq,
                left,
                right,
            } => {
                if let (Ok(lp), Ok(rp)) = (
                    expr_to_poly_with_zeros(left, zero_vars),
                    expr_to_poly_with_zeros(right, zero_vars),
                ) {
                    if let Ok(diff) = poly_sub(&lp, &rp) {
                        if !diff.is_empty() {
                            let mut forced_lead = None;
                            if let Some((v, c)) = single_atom_term(&lp) {
                                if !poly_mentions_var(&rp, &v) {
                                    let mut m = Monomial::new();
                                    m.insert(v, 1);
                                    forced_lead = Some((m, c));
                                }
                            } else if let Some((v, c)) = single_atom_term(&rp) {
                                if !poly_mentions_var(&lp, &v) {
                                    let mut m = Monomial::new();
                                    m.insert(v, 1);
                                    forced_lead = Some((m, -c));
                                }
                            }
                            eqs.push(EqRule {
                                poly: diff,
                                forced_lead,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    for &p in preds {
        visit(p, zero_vars, &mut eqs);
    }
    eqs
}

pub fn collect_equality_polys(preds: &[&Expr]) -> Vec<EqRule> {
    let empty = BTreeSet::new();
    collect_equality_polys_with_zeros(preds, &empty)
}

pub fn collect_nonneg_vars(givens: &[GivenBinding], preds: &[&Expr]) -> BTreeSet<String> {
    let mut vars = BTreeSet::new();
    for g in givens {
        if matches!(g.ty, Type::Nat) {
            vars.insert(g.name.clone());
        }
    }
    fn visit(e: &Expr, vars: &mut BTreeSet<String>) {
        match &e.kind {
            ExprKind::Binary {
                op: BinaryOp::And,
                left,
                right,
            } => {
                visit(left, vars);
                visit(right, vars);
            }
            ExprKind::Binary { op, left, right } if op.is_comparison() => {
                if let ExprKind::Var(name) = &left.kind {
                    if let Some(c) = eval_const_int(right) {
                        if (*op == BinaryOp::Ge && c >= 0) || (*op == BinaryOp::Gt && c >= -1) {
                            vars.insert(name.clone());
                        }
                    }
                }
                if let ExprKind::Var(name) = &right.kind {
                    if let Some(c) = eval_const_int(left) {
                        if (*op == BinaryOp::Le && c >= 0) || (*op == BinaryOp::Lt && c >= -1) {
                            vars.insert(name.clone());
                        }
                    }
                }
            }
            _ => {}
        }
    }
    for &p in preds {
        visit(p, &mut vars);
    }
    vars
}

pub fn collect_linear_ineqs(e: &Expr, ineqs: &mut Vec<Poly>) {
    match &e.kind {
        ExprKind::Binary {
            op: BinaryOp::And,
            left,
            right,
        } => {
            collect_linear_ineqs(left, ineqs);
            collect_linear_ineqs(right, ineqs);
        }
        ExprKind::Binary { op, left, right } if op.is_comparison() => {
            if let (Ok(lp), Ok(rp)) = (expr_to_poly(left), expr_to_poly(right)) {
                if let Ok(d) = poly_sub(&lp, &rp) {
                    if max_degree(&d) <= 1 {
                        match op {
                            BinaryOp::Ge => ineqs.push(d),
                            BinaryOp::Le => {
                                if let Ok(nd) = poly_neg(&d) {
                                    ineqs.push(nd);
                                }
                            }
                            BinaryOp::Gt => {
                                if let Ok(sd) = poly_sub(&d, &poly_const(1)) {
                                    ineqs.push(sd);
                                }
                            }
                            BinaryOp::Lt => {
                                if let Ok(nd) = poly_neg(&d) {
                                    if let Ok(sd) = poly_sub(&nd, &poly_const(1)) {
                                        ineqs.push(sd);
                                    }
                                }
                            }
                            BinaryOp::Eq => {
                                ineqs.push(d.clone());
                                if let Ok(nd) = poly_neg(&d) {
                                    ineqs.push(nd);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn base_linear_ineqs(givens: &[GivenBinding], preds: &[&Expr]) -> Vec<Poly> {
    let mut ineqs: Vec<Poly> = Vec::new();
    for g in givens {
        if matches!(g.ty, Type::Nat) {
            ineqs.push(poly_var(&g.name));
        }
    }
    for &p in preds {
        collect_linear_ineqs(p, &mut ineqs);
    }
    ineqs
}

pub fn is_linearly_nonneg(expr: &Expr, givens: &[GivenBinding], preds: &[&Expr]) -> bool {
    if !expr_is_syntactically_linear(expr) {
        return false;
    }
    let poly = match expr_to_poly(expr) {
        Ok(p) if max_degree(&p) <= 1 => p,
        _ => return false,
    };
    let linear_eqs: Vec<EqRule> = collect_equality_polys(preds)
        .into_iter()
        .filter(|r| max_degree(&r.poly) <= 1)
        .collect();
    let diff = reduce_poly_modulo(poly, &linear_eqs, false);
    if diff.is_empty() {
        return true;
    }
    let mut ineqs = base_linear_ineqs(givens, preds);
    if let Ok(neg_d) = poly_neg(&diff) {
        if let Ok(neg_goal) = poly_sub(&neg_d, &poly_const(1)) {
            ineqs.push(neg_goal);
            return fourier_motzkin_unsat(ineqs);
        }
    }
    false
}

pub fn collect_implied_zero_vars(givens: &[GivenBinding], preds: &[&Expr]) -> Vec<String> {
    let mut zeros = Vec::new();
    for g in givens {
        if !g.ty.is_numeric() {
            continue;
        }
        let v_expr = Expr {
            kind: ExprKind::Var(g.name.clone()),
            span: g.span,
        };
        let neg_v_expr = Expr {
            kind: ExprKind::Unary {
                op: UnaryOp::Neg,
                expr: Box::new(v_expr.clone()),
            },
            span: g.span,
        };
        if is_linearly_nonneg(&v_expr, givens, preds)
            && is_linearly_nonneg(&neg_v_expr, givens, preds)
        {
            zeros.push(g.name.clone());
        }
    }
    zeros
}

pub fn collect_implied_zero_eqs(givens: &[GivenBinding], preds: &[&Expr]) -> Vec<EqRule> {
    collect_implied_zero_vars(givens, preds)
        .into_iter()
        .map(|name| {
            let mut m = Monomial::new();
            m.insert(name, 1);
            let mut p = Poly::new();
            p.insert(m.clone(), 1);
            EqRule {
                poly: p,
                forced_lead: Some((m, 1)),
            }
        })
        .collect()
}

pub struct MulConeFactors<'a> {
    pub paired: Vec<(&'a Expr, u128)>,
    pub odd: Vec<&'a Expr>,
}

fn expr_structurally_eq(a: &Expr, b: &Expr) -> bool {
    match (&a.kind, &b.kind) {
        (ExprKind::IntLit(x), ExprKind::IntLit(y)) => x == y,
        (ExprKind::BoolLit(x), ExprKind::BoolLit(y)) => x == y,
        (ExprKind::Var(x), ExprKind::Var(y)) => x == y,
        (ExprKind::ListLit(xs), ExprKind::ListLit(ys)) => {
            xs.len() == ys.len()
                && xs
                    .iter()
                    .zip(ys.iter())
                    .all(|(x, y)| expr_structurally_eq(x, y))
        }
        (
            ExprKind::Unary { op: op1, expr: e1 },
            ExprKind::Unary { op: op2, expr: e2 },
        ) => op1 == op2 && expr_structurally_eq(e1, e2),
        (
            ExprKind::Binary {
                op: op1,
                left: l1,
                right: r1,
            },
            ExprKind::Binary {
                op: op2,
                left: l2,
                right: r2,
            },
        ) => op1 == op2 && expr_structurally_eq(l1, l2) && expr_structurally_eq(r1, r2),
        (
            ExprKind::Call {
                name: n1, args: a1, ..
            },
            ExprKind::Call {
                name: n2, args: a2, ..
            },
        ) => {
            n1 == n2
                && a1.len() == a2.len()
                && a1
                    .iter()
                    .zip(a2.iter())
                    .all(|(x, y)| expr_structurally_eq(x, y))
        }
        (
            ExprKind::If {
                cond: c1,
                then_branch: t1,
                else_branch: e1,
            },
            ExprKind::If {
                cond: c2,
                then_branch: t2,
                else_branch: e2,
            },
        ) => {
            expr_structurally_eq(c1, c2)
                && expr_structurally_eq(t1, t2)
                && expr_structurally_eq(e1, e2)
        }
        _ => false,
    }
}

fn expr_is_total_bool(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::BoolLit(_) | ExprKind::Var(_) => true,
        ExprKind::Unary {
            op: UnaryOp::Not,
            expr,
        } => expr_is_total_bool(expr),
        ExprKind::Binary {
            op: BinaryOp::And | BinaryOp::Or | BinaryOp::Implies,
            left,
            right,
        } => expr_is_total_bool(left) && expr_is_total_bool(right),
        ExprKind::Binary { op, left, right } if op.is_comparison() => {
            expr_is_total_numeric(left) && expr_is_total_numeric(right)
        }
        _ => false,
    }
}

fn expr_is_total_numeric(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::IntLit(_) | ExprKind::Var(_) => true,
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr,
        } => expr_is_total_numeric(expr),
        ExprKind::Binary {
            op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul,
            left,
            right,
        } => expr_is_total_numeric(left) && expr_is_total_numeric(right),
        ExprKind::Binary {
            op: BinaryOp::Pow,
            left,
            right,
        } => expr_is_total_numeric(left) && eval_const_int(right).is_some_and(|k| k >= 0),
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            expr_is_total_bool(cond)
                && expr_is_total_numeric(then_branch)
                && expr_is_total_numeric(else_branch)
        }
        _ => false,
    }
}

fn flatten_mul_factors<'a>(
    expr: &'a Expr,
    mult: u128,
    out: &mut Vec<(&'a Expr, u128)>,
) -> Result<(), (Span, String, String)> {
    match &expr.kind {
        ExprKind::Binary {
            op: BinaryOp::Mul,
            left,
            right,
        } => {
            flatten_mul_factors(left, mult, out)?;
            flatten_mul_factors(right, mult, out)
        }
        ExprKind::Binary {
            op: BinaryOp::Pow,
            left,
            right,
        } => {
            let k = eval_const_int(right).ok_or_else(|| {
                (
                    right.span,
                    "`by sos` exponent must be a constant non-negative integer".to_string(),
                    "use a constant integer exponent such as `^2`".to_string(),
                )
            })?;
            if k < 0 {
                return Err((
                    right.span,
                    "negative exponent is not allowed in `by sos`".to_string(),
                    "use even non-negative powers such as `^2` or `^4`".to_string(),
                ));
            }
            if k == 0 {
                expr_to_poly(left).map(|_| ()).map_err(|e| {
                    (
                        left.span,
                        e,
                        "only polynomial subexpressions are allowed inside `by sos`".to_string(),
                    )
                })?;
                return Ok(());
            }
            let ku = k as u128;
            let new_mult = mult.checked_mul(ku).ok_or_else(|| {
                (
                    right.span,
                    "exponent multiplicity overflow in `by sos`".to_string(),
                    "use a smaller constant integer exponent".to_string(),
                )
            })?;
            flatten_mul_factors(left, new_mult, out)
        }
        _ => {
            out.push((expr, mult));
            Ok(())
        }
    }
}

pub fn decompose_mul_factors<'a>(
    expr: &'a Expr,
) -> Result<MulConeFactors<'a>, (Span, String, String)> {
    let mut raw: Vec<(&'a Expr, u128)> = Vec::new();
    flatten_mul_factors(expr, 1, &mut raw)?;

    enum GroupKey<'a> {
        Poly(Poly),
        TotalNonPoly(&'a Expr),
        Unpairable,
    }
    struct Group<'a> {
        key: GroupKey<'a>,
        rep: &'a Expr,
        mult: u128,
    }

    let mut groups: Vec<Group<'a>> = Vec::new();
    for (factor, mult) in raw {
        if let Ok(poly) = expr_to_poly(factor) {
            if let Some(g) = groups
                .iter_mut()
                .find(|g| matches!(&g.key, GroupKey::Poly(p) if *p == poly))
            {
                g.mult = g.mult.checked_add(mult).ok_or_else(|| {
                    (
                        factor.span,
                        "factor multiplicity overflow in `by sos`".to_string(),
                        "use smaller exponents in the `by sos` certificate".to_string(),
                    )
                })?;
            } else {
                groups.push(Group {
                    key: GroupKey::Poly(poly),
                    rep: factor,
                    mult,
                });
            }
        } else if expr_is_total_numeric(factor) {
            if let Some(g) = groups.iter_mut().find(|g| {
                matches!(&g.key, GroupKey::TotalNonPoly(e) if expr_structurally_eq(e, factor))
            }) {
                g.mult = g.mult.checked_add(mult).ok_or_else(|| {
                    (
                        factor.span,
                        "factor multiplicity overflow in `by sos`".to_string(),
                        "use smaller exponents in the `by sos` certificate".to_string(),
                    )
                })?;
            } else {
                groups.push(Group {
                    key: GroupKey::TotalNonPoly(factor),
                    rep: factor,
                    mult,
                });
            }
        } else {
            groups.push(Group {
                key: GroupKey::Unpairable,
                rep: factor,
                mult: 1,
            });
        }
    }

    let mut paired = Vec::new();
    let mut odd = Vec::new();
    for g in groups {
        match g.key {
            GroupKey::Unpairable => odd.push(g.rep),
            GroupKey::Poly(_) | GroupKey::TotalNonPoly(_) => {
                let pairs = g.mult / 2;
                if pairs > 0 {
                    paired.push((g.rep, pairs));
                }
                if g.mult % 2 == 1 {
                    odd.push(g.rep);
                }
            }
        }
    }

    Ok(MulConeFactors { paired, odd })
}

pub fn check_cone_nonneg(
    expr: &Expr,
    nonneg_vars: &BTreeSet<String>,
    givens: &[GivenBinding],
    preds: &[&Expr],
    defs: &HashMap<String, &DefDecl>,
) -> Result<(), (Span, String, String)> {
    match &expr.kind {
        ExprKind::IntLit(v) => {
            if *v >= 0 {
                Ok(())
            } else {
                Err((
                    expr.span,
                    format!("negative literal `{}` in `by sos` cone certificate", v),
                    "wrap negative factors inside an even power or factor signs into a square"
                        .to_string(),
                ))
            }
        }
        ExprKind::Var(name) => {
            if nonneg_vars.contains(name) || is_linearly_nonneg(expr, givens, preds) {
                Ok(())
            } else {
                Err((
                    expr.span,
                    format!(
                        "variable `{}` of type `Int` may be negative in `by sos` cone certificate",
                        name
                    ),
                    format!(
                        "declare `{}: Nat`, add `where {} >= 0`, or square it `({}^2)`",
                        name, name, name
                    ),
                ))
            }
        }
        ExprKind::Call { name, .. } => {
            if defs.get(name).is_some_and(|d| d.ret_ty == Type::Nat)
                || is_linearly_nonneg(expr, givens, preds)
            {
                expr_to_poly(expr).map(|_| ()).map_err(|e| {
                    (
                        expr.span,
                        e,
                        "only polynomial subexpressions are allowed inside `by sos`".to_string(),
                    )
                })
            } else {
                Err((
                    expr.span,
                    format!(
                        "function call `{}` is not guaranteed non-negative in `by sos` cone certificate",
                        name
                    ),
                    format!(
                        "ensure `{}` returns `Nat`, wrap it in an even power `(...)^2`, or prove non-negativity explicitly",
                        name
                    ),
                ))
            }
        }
        ExprKind::Unary { op: UnaryOp::Neg, .. } => {
            if is_linearly_nonneg(expr, givens, preds) {
                Ok(())
            } else {
                Err((
                    expr.span,
                    "unary negation outside an even power is not guaranteed non-negative"
                        .to_string(),
                    "move minus signs inside an even power like `(... )^2` or add ordering hypotheses".to_string(),
                ))
            }
        }
        ExprKind::Binary {
            op: BinaryOp::Sub, ..
        } => {
            if is_linearly_nonneg(expr, givens, preds) {
                Ok(())
            } else {
                Err((
                    expr.span,
                    "top-level subtraction `-` outside an even power is not guaranteed non-negative"
                        .to_string(),
                    "express differences inside squares `(A - B)^2`, add ordering hypotheses (`when A >= B`), or use non-negative products"
                        .to_string(),
                ))
            }
        }
        ExprKind::Binary {
            op: BinaryOp::Add,
            left,
            right,
        } => {
            if is_linearly_nonneg(expr, givens, preds) {
                return Ok(());
            }
            check_cone_nonneg(left, nonneg_vars, givens, preds, defs)?;
            check_cone_nonneg(right, nonneg_vars, givens, preds, defs)
        }
        ExprKind::Binary {
            op: BinaryOp::Mul, ..
        } => {
            if is_linearly_nonneg(expr, givens, preds) {
                return Ok(());
            }
            let factors = decompose_mul_factors(expr)?;
            for rem in factors.odd {
                check_cone_nonneg(rem, nonneg_vars, givens, preds, defs)?;
            }
            Ok(())
        }
        ExprKind::Binary {
            op: BinaryOp::Pow,
            left,
            right,
        } => {
            let k = eval_const_int(right).ok_or_else(|| {
                (
                    right.span,
                    "`by sos` exponent must be a constant non-negative integer".to_string(),
                    "use a constant integer exponent such as `^2`".to_string(),
                )
            })?;
            if k < 0 {
                return Err((
                    right.span,
                    "negative exponent is not allowed in `by sos`".to_string(),
                    "use even non-negative powers such as `^2` or `^4`".to_string(),
                ));
            }
            if k % 2 == 0 {
                // Any integer polynomial raised to an even power >= 0 is always >= 0!
                expr_to_poly(left).map(|_| ()).map_err(|e| {
                    (
                        left.span,
                        e,
                        "only polynomial subexpressions are allowed inside `by sos`".to_string(),
                    )
                })
            } else {
                check_cone_nonneg(left, nonneg_vars, givens, preds, defs)
            }
        }
        _ => Err((
            expr.span,
            "unsupported construct in `by sos` cone certificate".to_string(),
            "use sums and products of squares `(...)^2`, non-negative `Nat` terms, or linearly ordered differences".to_string(),
        )),
    }
}

fn zero_subst_map(zero_vars: &BTreeSet<String>, span: Span) -> HashMap<String, Expr> {
    zero_vars
        .iter()
        .map(|name| {
            (
                name.clone(),
                Expr {
                    kind: ExprKind::IntLit(0),
                    span,
                },
            )
        })
        .collect()
}

fn try_decide_cond(
    cond: &Expr,
    givens: &[GivenBinding],
    preds: &[&Expr],
    defs: &HashMap<String, &DefDecl>,
) -> Option<bool> {
    match &cond.kind {
        ExprKind::BoolLit(b) => Some(*b),
        ExprKind::Unary {
            op: UnaryOp::Not,
            expr,
        } => try_decide_cond(expr, givens, preds, defs).map(|b| !b),
        ExprKind::Binary {
            op: BinaryOp::And,
            left,
            right,
        } => {
            let l = try_decide_cond(left, givens, preds, defs);
            let r = try_decide_cond(right, givens, preds, defs);
            match (l, r) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(true), Some(true)) => Some(true),
                _ => None,
            }
        }
        ExprKind::Binary {
            op: BinaryOp::Or,
            left,
            right,
        } => {
            let l = try_decide_cond(left, givens, preds, defs);
            let r = try_decide_cond(right, givens, preds, defs);
            match (l, r) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (Some(false), Some(false)) => Some(false),
                _ => None,
            }
        }
        ExprKind::Binary { op, left, right } if op.is_comparison() => {
            if check_linear(cond, cond.span, givens, preds, defs).is_ok() {
                return Some(true);
            }
            let cmp = |neg_op: BinaryOp| Expr {
                kind: ExprKind::Binary {
                    op: neg_op,
                    left: left.clone(),
                    right: right.clone(),
                },
                span: cond.span,
            };
            let is_false = match op {
                BinaryOp::Eq => {
                    check_linear(&cmp(BinaryOp::Gt), cond.span, givens, preds, defs).is_ok()
                        || check_linear(&cmp(BinaryOp::Lt), cond.span, givens, preds, defs).is_ok()
                }
                BinaryOp::Ne => {
                    check_linear(&cmp(BinaryOp::Eq), cond.span, givens, preds, defs).is_ok()
                }
                BinaryOp::Ge => {
                    check_linear(&cmp(BinaryOp::Lt), cond.span, givens, preds, defs).is_ok()
                }
                BinaryOp::Gt => {
                    check_linear(&cmp(BinaryOp::Le), cond.span, givens, preds, defs).is_ok()
                }
                BinaryOp::Le => {
                    check_linear(&cmp(BinaryOp::Gt), cond.span, givens, preds, defs).is_ok()
                }
                BinaryOp::Lt => {
                    check_linear(&cmp(BinaryOp::Ge), cond.span, givens, preds, defs).is_ok()
                }
                _ => false,
            };
            if is_false {
                Some(false)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn simplify_instantiated_body(
    expr: &Expr,
    givens: &[GivenBinding],
    preds: &[&Expr],
    defs: &HashMap<String, &DefDecl>,
) -> Expr {
    let kind = match &expr.kind {
        ExprKind::IntLit(v) => ExprKind::IntLit(*v),
        ExprKind::BoolLit(b) => ExprKind::BoolLit(*b),
        ExprKind::Var(n) => ExprKind::Var(n.clone()),
        ExprKind::ListLit(items) => ExprKind::ListLit(
            items
                .iter()
                .map(|i| simplify_instantiated_body(i, givens, preds, defs))
                .collect(),
        ),
        ExprKind::Unary { op, expr: inner } => ExprKind::Unary {
            op: *op,
            expr: Box::new(simplify_instantiated_body(inner, givens, preds, defs)),
        },
        ExprKind::Binary { op, left, right } => ExprKind::Binary {
            op: *op,
            left: Box::new(simplify_instantiated_body(left, givens, preds, defs)),
            right: Box::new(simplify_instantiated_body(right, givens, preds, defs)),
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
                .map(|a| simplify_instantiated_body(a, givens, preds, defs))
                .collect(),
        },
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => match try_decide_cond(cond, givens, preds, defs) {
            Some(true) => {
                return simplify_instantiated_body(then_branch, givens, preds, defs);
            }
            Some(false) => {
                return simplify_instantiated_body(else_branch, givens, preds, defs);
            }
            None => ExprKind::If {
                cond: Box::new(simplify_instantiated_body(cond, givens, preds, defs)),
                then_branch: Box::new(simplify_instantiated_body(then_branch, givens, preds, defs)),
                else_branch: Box::new(simplify_instantiated_body(else_branch, givens, preds, defs)),
            },
        },
    };
    Expr {
        kind,
        span: expr.span,
    }
}

fn nat_subtractions_nonneg(
    expr: &Expr,
    givens: &[GivenBinding],
    preds: &[&Expr],
    defs: &HashMap<String, &DefDecl>,
    in_nat_pos: bool,
) -> bool {
    match &expr.kind {
        ExprKind::IntLit(v) => !in_nat_pos || *v >= 0,
        ExprKind::BoolLit(_) | ExprKind::Var(_) => true,
        ExprKind::ListLit(items) => items
            .iter()
            .all(|e| nat_subtractions_nonneg(e, givens, preds, defs, false)),
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr: inner,
        } => !in_nat_pos && nat_subtractions_nonneg(inner, givens, preds, defs, false),
        ExprKind::Unary { expr: inner, .. } => {
            nat_subtractions_nonneg(inner, givens, preds, defs, false)
        }
        ExprKind::Binary { op, left, right } => {
            if *op == BinaryOp::Sub && in_nat_pos {
                if !is_linearly_nonneg(expr, givens, preds) {
                    return false;
                }
            } else if matches!(op, BinaryOp::Div | BinaryOp::Mod) && in_nat_pos {
                return false;
            }
            nat_subtractions_nonneg(left, givens, preds, defs, in_nat_pos)
                && nat_subtractions_nonneg(right, givens, preds, defs, in_nat_pos)
        }
        ExprKind::Call { name, args, .. } => {
            if let Some(d) = defs.get(name) {
                for (a, (_, pty, _)) in args.iter().zip(d.params.iter()) {
                    let arg_nat = matches!(pty, Type::Nat);
                    if arg_nat && !is_linearly_nonneg(a, givens, preds) {
                        return false;
                    }
                    if !nat_subtractions_nonneg(a, givens, preds, defs, arg_nat) {
                        return false;
                    }
                }
                true
            } else {
                args.iter()
                    .all(|a| nat_subtractions_nonneg(a, givens, preds, defs, false))
            }
        }
        ExprKind::If { .. } => !in_nat_pos,
    }
}

fn collect_calls<'a>(expr: &'a Expr, out: &mut Vec<&'a Expr>) {
    match &expr.kind {
        ExprKind::Call { args, .. } => {
            out.push(expr);
            for a in args {
                collect_calls(a, out);
            }
        }
        ExprKind::ListLit(items) => {
            for e in items {
                collect_calls(e, out);
            }
        }
        ExprKind::Unary { expr, .. } => collect_calls(expr, out),
        ExprKind::Binary { left, right, .. } => {
            collect_calls(left, out);
            collect_calls(right, out);
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_calls(cond, out);
            collect_calls(then_branch, out);
            collect_calls(else_branch, out);
        }
        ExprKind::IntLit(_) | ExprKind::BoolLit(_) | ExprKind::Var(_) => {}
    }
}

pub fn collect_def_unfold_eqs(
    exprs: &[&Expr],
    givens: &[GivenBinding],
    preds: &[&Expr],
    defs: &HashMap<String, &DefDecl>,
    zero_vars: &BTreeSet<String>,
) -> Vec<EqRule> {
    if defs.is_empty() {
        return Vec::new();
    }
    let zmap = if exprs.is_empty() {
        HashMap::new()
    } else {
        zero_subst_map(zero_vars, exprs[0].span)
    };
    let mut frontier: Vec<Expr> = exprs
        .iter()
        .map(|e| {
            if zmap.is_empty() {
                (*e).clone()
            } else {
                subst_exprs_in_expr(e, &zmap)
            }
        })
        .collect();
    let mut eqs = Vec::new();
    let mut seen_atoms: HashSet<String> = HashSet::new();

    for _round in 0..8 {
        if frontier.is_empty() || seen_atoms.len() >= 32 {
            break;
        }
        let mut next_frontier = Vec::new();
        for root in &frontier {
            let mut calls = Vec::new();
            collect_calls(root, &mut calls);
            for call_expr in calls {
                if seen_atoms.len() >= 32 {
                    break;
                }
                let ExprKind::Call { name, args, .. } = &call_expr.kind else {
                    continue;
                };
                let Some(def) = defs.get(name) else {
                    continue;
                };
                if args.len() != def.params.len() {
                    continue;
                }
                let norm_args: Vec<Expr> = args
                    .iter()
                    .map(|a| {
                        if zmap.is_empty() {
                            a.clone()
                        } else {
                            subst_exprs_in_expr(a, &zmap)
                        }
                    })
                    .collect();
                let mut args_valid = true;
                let mut subst_map = HashMap::new();
                for ((pname, pty, _), arg_e) in def.params.iter().zip(norm_args.iter()) {
                    if matches!(pty, Type::Nat)
                        && (!is_linearly_nonneg(arg_e, givens, preds)
                            || !nat_subtractions_nonneg(arg_e, givens, preds, defs, true))
                    {
                        args_valid = false;
                        break;
                    }
                    subst_map.insert(pname.clone(), arg_e.clone());
                }
                if !args_valid {
                    continue;
                }

                let Ok(call_poly) = expr_to_poly_with_zeros(call_expr, zero_vars) else {
                    continue;
                };
                let Some((atom, coeff)) = single_atom_term(&call_poly) else {
                    continue;
                };
                if coeff != 1 || seen_atoms.contains(&atom) {
                    continue;
                }

                let inst = subst_exprs_in_expr(&def.body, &subst_map);
                let simp_rhs = simplify_instantiated_body(&inst, givens, preds, defs);
                let ret_nat = matches!(def.ret_ty, Type::Nat);
                if !nat_subtractions_nonneg(&simp_rhs, givens, preds, defs, ret_nat) {
                    continue;
                }
                let Ok(rhs_poly) = expr_to_poly_with_zeros(&simp_rhs, zero_vars) else {
                    continue;
                };
                if poly_mentions_var(&rhs_poly, &atom) {
                    continue;
                }
                let Ok(diff) = poly_sub(&call_poly, &rhs_poly) else {
                    continue;
                };
                seen_atoms.insert(atom.clone());
                if !diff.is_empty() {
                    let mut m = Monomial::new();
                    m.insert(atom, 1);
                    eqs.push(EqRule {
                        poly: diff,
                        forced_lead: Some((m, 1)),
                    });
                }
                next_frontier.push(simp_rhs);
            }
        }
        frontier = next_frontier;
    }
    eqs
}

pub fn check_ring(
    goal: &Expr,
    goal_span: Span,
    givens: &[GivenBinding],
    preds: &[&Expr],
    defs: &HashMap<String, &DefDecl>,
) -> Result<(), Diagnostic> {
    let (lhs, rhs) = match &goal.kind {
        ExprKind::Binary {
            op: BinaryOp::Eq,
            left,
            right,
        } => (left, right),
        _ => {
            return Err(Diagnostic::error(
                "EFM0205",
                "`by ring` requires an equality goal (`LHS == RHS`)".to_string(),
                goal_span,
                "not an equality",
            )
            .with_help("for polynomial inequalities, use `by sos(<certificate>)` instead"));
        }
    };

    let zero_vars: BTreeSet<String> = collect_implied_zero_vars(givens, preds).into_iter().collect();

    let lp = expr_to_poly_with_zeros(lhs, &zero_vars).map_err(|msg| {
        Diagnostic::error("EFM0205", msg, lhs.span, "not a ring polynomial")
    })?;
    let rp = expr_to_poly_with_zeros(rhs, &zero_vars).map_err(|msg| {
        Diagnostic::error("EFM0205", msg, rhs.span, "not a ring polynomial")
    })?;
    let diff = poly_sub(&lp, &rp).map_err(|msg| {
        Diagnostic::error("EFM0205", msg, goal_span, "polynomial arithmetic overflow")
    })?;

    let mut eqs = collect_equality_polys_with_zeros(preds, &zero_vars);
    eqs.extend(collect_implied_zero_eqs(givens, preds));
    let mut unfold_roots: Vec<&Expr> = Vec::with_capacity(2 + preds.len());
    unfold_roots.push(lhs);
    unfold_roots.push(rhs);
    unfold_roots.extend(preds.iter().copied());
    eqs.extend(collect_def_unfold_eqs(
        &unfold_roots,
        givens,
        preds,
        defs,
        &zero_vars,
    ));
    let residual = reduce_poly_modulo(diff, &eqs, false);

    if residual.is_empty() {
        Ok(())
    } else {
        let res_str = format_poly(&residual);
        Err(Diagnostic::error(
            "EFM0205",
            "polynomial identity failed in `by ring`".to_string(),
            goal_span,
            format!("non-zero residual: {}", res_str),
        )
        .with_note(format!("simplified (LHS - RHS) = {}", res_str))
        .with_help(
            "fix the algebraic coefficients or check missing equality assumptions in scope",
        ))
    }
}

pub fn goals_algebraically_eq(a: &Expr, b: &Expr) -> bool {
    if a.canonical_text() == b.canonical_text() {
        return true;
    }
    match (&a.kind, &b.kind) {
        (
            ExprKind::Binary {
                op: BinaryOp::And,
                left: l1,
                right: r1,
            },
            ExprKind::Binary {
                op: BinaryOp::And,
                left: l2,
                right: r2,
            },
        ) => goals_algebraically_eq(l1, l2) && goals_algebraically_eq(r1, r2),
        (
            ExprKind::Binary {
                op: BinaryOp::Eq,
                left: l1,
                right: r1,
            },
            ExprKind::Binary {
                op: BinaryOp::Eq,
                left: l2,
                right: r2,
            },
        ) => {
            let (Ok(lp1), Ok(rp1), Ok(lp2), Ok(rp2)) = (
                expr_to_poly(l1),
                expr_to_poly(r1),
                expr_to_poly(l2),
                expr_to_poly(r2),
            ) else {
                return false;
            };
            let (Ok(d1), Ok(d2)) = (poly_sub(&lp1, &rp1), poly_sub(&lp2, &rp2)) else {
                return false;
            };
            d1 == d2 || poly_neg(&d1).ok().as_ref() == Some(&d2)
        }
        (ExprKind::Binary { op: op1, left: l1, right: r1 }, ExprKind::Binary { op: op2, left: l2, right: r2 }) => {
            fn norm<'a>(op: BinaryOp, l: &'a Expr, r: &'a Expr) -> Option<(bool, &'a Expr, &'a Expr)> {
                match op {
                    BinaryOp::Ge => Some((false, l, r)),
                    BinaryOp::Le => Some((false, r, l)),
                    BinaryOp::Gt => Some((true, l, r)),
                    BinaryOp::Lt => Some((true, r, l)),
                    _ => None,
                }
            }
            let (Some((s1, gl1, gr1)), Some((s2, gl2, gr2))) = (norm(*op1, l1, r1), norm(*op2, l2, r2)) else {
                return false;
            };
            if s1 != s2 {
                return false;
            }
            let (Ok(lp1), Ok(rp1), Ok(lp2), Ok(rp2)) = (
                expr_to_poly(gl1),
                expr_to_poly(gr1),
                expr_to_poly(gl2),
                expr_to_poly(gr2),
            ) else {
                return false;
            };
            let (Ok(d1), Ok(d2)) = (poly_sub(&lp1, &rp1), poly_sub(&lp2, &rp2)) else {
                return false;
            };
            d1 == d2
        }
        _ => false,
    }
}

pub fn check_sos(
    cert: &Expr,
    goal: &Expr,
    goal_span: Span,
    givens: &[GivenBinding],
    preds: &[&Expr],
    defs: &HashMap<String, &DefDecl>,
) -> Result<(), Diagnostic> {
    let (lhs, rhs, strict) = match &goal.kind {
        ExprKind::Binary {
            op: BinaryOp::Ge,
            left,
            right,
        } => (left, right, false),
        ExprKind::Binary {
            op: BinaryOp::Le,
            left,
            right,
        } => (right, left, false),
        ExprKind::Binary {
            op: BinaryOp::Gt,
            left,
            right,
        } => (left, right, true),
        ExprKind::Binary {
            op: BinaryOp::Lt,
            left,
            right,
        } => (right, left, true),
        _ => {
            return Err(Diagnostic::error(
                "EFM0206",
                "`by sos(...)` requires an inequality goal (`>=`, `<=`, `>`, or `<`)".to_string(),
                goal_span,
                "got non-inequality goal (use `by ring` or `by induction` for equalities)",
            ));
        }
    };

    let nonneg_vars = collect_nonneg_vars(givens, preds);
    if let Err((span, msg, help)) = check_cone_nonneg(cert, &nonneg_vars, givens, preds, defs) {
        return Err(Diagnostic::error("EFM0206", msg, span, "cone violation").with_help(help));
    }

    let zero_vars: BTreeSet<String> = collect_implied_zero_vars(givens, preds).into_iter().collect();

    let lp = expr_to_poly_with_zeros(lhs, &zero_vars).map_err(|msg| {
        Diagnostic::error("EFM0205", msg, lhs.span, "not a polynomial")
    })?;
    let rp = expr_to_poly_with_zeros(rhs, &zero_vars).map_err(|msg| {
        Diagnostic::error("EFM0205", msg, rhs.span, "not a polynomial")
    })?;
    let cp = expr_to_poly_with_zeros(cert, &zero_vars).map_err(|msg| {
        Diagnostic::error("EFM0205", msg, cert.span, "not a polynomial")
    })?;

    let gap = poly_sub(&lp, &rp).map_err(|msg| {
        Diagnostic::error("EFM0205", msg, goal_span, "polynomial arithmetic overflow")
    })?;
    let raw_residual = poly_sub(&gap, &cp).map_err(|msg| {
        Diagnostic::error("EFM0205", msg, cert.span, "polynomial arithmetic overflow")
    })?;

    let mut eqs = collect_equality_polys_with_zeros(preds, &zero_vars);
    eqs.extend(collect_implied_zero_eqs(givens, preds));
    let mut unfold_roots: Vec<&Expr> = Vec::with_capacity(3 + preds.len());
    unfold_roots.push(lhs);
    unfold_roots.push(rhs);
    unfold_roots.push(cert);
    unfold_roots.extend(preds.iter().copied());
    eqs.extend(collect_def_unfold_eqs(
        &unfold_roots,
        givens,
        preds,
        defs,
        &zero_vars,
    ));
    let residual = reduce_poly_modulo(raw_residual, &eqs, true);

    if !residual.is_empty() {
        let res_str = format_poly(&residual);
        return Err(Diagnostic::error(
            "EFM0205",
            "`by sos` certificate does not cancel the inequality gap".to_string(),
            cert.span,
            format!("uncancelled residual: {}", res_str),
        )
        .with_note(format!("(LHS - RHS) - certificate = {}", res_str))
        .with_help(
            "add or adjust non-negative squares `(...)^2` or `Nat` products to cancel this residual",
        ));
    }

    if strict {
        let const_term = cp.get(&Monomial::new()).copied().unwrap_or(0);
        if const_term <= 0 {
            return Err(Diagnostic::error(
                "EFM0206",
                "`by sos` proved `>=`, not strict `>` (no positive constant lower bound)"
                    .to_string(),
                goal_span,
                "weak inequality proved instead of strict",
            )
            .with_help(
                "change `>` to `>=` or provide a certificate with a strictly positive constant term",
            ));
        }
    }

    Ok(())
}

/// Linear arithmetic checker via linear equality reduction + Fourier-Motzkin elimination.
pub fn check_linear(
    goal: &Expr,
    goal_span: Span,
    givens: &[GivenBinding],
    preds: &[&Expr],
    defs: &std::collections::HashMap<String, &DefDecl>,
) -> Result<(), Diagnostic> {
    let (lhs, rhs, kind) = match &goal.kind {
        ExprKind::Binary {
            op: BinaryOp::Eq,
            left,
            right,
        } => (left, right, 0i8), // lhs - rhs == 0
        ExprKind::Binary {
            op: BinaryOp::Ge,
            left,
            right,
        } => (left, right, 1i8), // lhs - rhs >= 0
        ExprKind::Binary {
            op: BinaryOp::Le,
            left,
            right,
        } => (right, left, 1i8),
        ExprKind::Binary {
            op: BinaryOp::Gt,
            left,
            right,
        } => (left, right, 2i8), // lhs - rhs - 1 >= 0
        ExprKind::Binary {
            op: BinaryOp::Lt,
            left,
            right,
        } => (right, left, 2i8),
        _ => {
            return Err(Diagnostic::error(
                "EFM0204",
                "`by linear` requires an arithmetic comparison (`==`, `<=`, `>=`, `<`, `>`)"
                    .to_string(),
                goal_span,
                "not a linear arithmetic comparison",
            ));
        }
    };

    let lp = expr_to_poly(lhs).map_err(|msg| {
        Diagnostic::error("EFM0204", msg, lhs.span, "not an arithmetic expression")
    })?;
    let rp = expr_to_poly(rhs).map_err(|msg| {
        Diagnostic::error("EFM0204", msg, rhs.span, "not an arithmetic expression")
    })?;
    let raw_diff = poly_sub(&lp, &rp).map_err(|msg| {
        Diagnostic::error("EFM0204", msg, goal_span, "arithmetic overflow")
    })?;
    let eqs = collect_equality_polys(preds);
    let diff = reduce_poly_modulo(raw_diff, &eqs, false);

    if max_degree(&diff) >= 2 {
        let nonlin: Vec<String> = diff
            .keys()
            .filter(|m| m.values().sum::<u32>() >= 2)
            .map(format_monomial)
            .collect();
        let term = nonlin.first().cloned().unwrap_or_else(|| "nonlinear term".to_string());
        return Err(Diagnostic::error(
            "EFM0204",
            format!("`by linear` stalled on nonlinear term `{}`", term),
            goal_span,
            format!("nonlinear term `{}` cannot be solved linearly", term),
        )
        .with_note(format!("nonlinear terms present: {}", nonlin.join(", ")))
        .with_help(
            "switch to `by ring` (for equalities), `by sos(...)` (for polynomial inequalities), or introduce a bounding `claim`",
        ));
    }

    if kind == 0 {
        if diff.is_empty() {
            return Ok(());
        }
        return Err(Diagnostic::error(
            "EFM0204",
            "`by linear` could not prove linear equality".to_string(),
            goal_span,
            format!("remaining residual: {}", format_poly(&diff)),
        ));
    }

    // Also try finite exhaustive check when domain is explicitly bounded
    if let Some(envs) = infer_finite_domain(givens, preds, 2_000) {
        if !envs.is_empty() {
            let mut all_ok = true;
            for env in &envs {
                let mut ok = true;
                for &p in preds {
                    if !matches!(crate::eval::eval_expr(p, env, defs, 0), Ok(crate::eval::Value::Bool(true))) {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    if !matches!(crate::eval::eval_expr(goal, env, defs, 0), Ok(crate::eval::Value::Bool(true))) {
                        all_ok = false;
                        break;
                    }
                }
            }
            if all_ok {
                return Ok(());
            }
        }
    }

    // Fourier-Motzkin over all linear inequalities in scope + negated goal!
    let mut ineqs = base_linear_ineqs(givens, preds);

    // Negate target >= 0 (or target - 1 >= 0): negation is -target - 1 >= 0 (or -target >= 0 for strict)
    let neg_goal = if kind == 1 {
        poly_sub(&poly_neg(&diff).unwrap_or_default(), &poly_const(1))
    } else {
        poly_neg(&diff)
    };
    if let Ok(ng) = neg_goal {
        ineqs.push(ng);
    }

    if fourier_motzkin_unsat(ineqs) {
        return Ok(());
    }

    Err(Diagnostic::error(
        "EFM0204",
        "`by linear` could not prove linear inequality from context".to_string(),
        goal_span,
        format!("unbridged gap: {} >= 0", format_poly(&diff)),
    )
    .with_help("add missing hypotheses (`where`/`assume`) or strengthen an intermediate `claim`"))
}

fn gcd_u128(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn normalize_linear_poly(p: Poly) -> Poly {
    if p.is_empty() {
        return p;
    }
    let mut g = 0u128;
    for &c in p.values() {
        g = gcd_u128(g, c.unsigned_abs());
        if g == 1 {
            return p;
        }
    }
    if g <= 1 {
        return p;
    }
    let gi = g as i128;
    p.into_iter().map(|(m, c)| (m, c / gi)).collect()
}

pub fn fourier_motzkin_unsat(mut system: Vec<Poly>) -> bool {
    for p in &system {
        if p.keys().all(|m| m.is_empty()) {
            let c = p.get(&Monomial::new()).copied().unwrap_or(0);
            if c < 0 {
                return true;
            }
        }
    }

    let mut vars = BTreeSet::new();
    for p in &system {
        for m in p.keys() {
            for v in m.keys() {
                vars.insert(v.clone());
            }
        }
    }

    for v in vars {
        let mut pos = Vec::new();
        let mut neg = Vec::new();
        let mut zero = Vec::new();

        let mut vm = Monomial::new();
        vm.insert(v.clone(), 1);

        for p in system {
            let const_only = p.keys().all(|m| m.is_empty());
            if const_only {
                let c = p.get(&Monomial::new()).copied().unwrap_or(0);
                if c < 0 {
                    return true;
                }
                continue;
            }
            let c = p.get(&vm).copied().unwrap_or(0);
            if c > 0 {
                pos.push((c, p));
            } else if c < 0 {
                neg.push((-c, p));
            } else {
                zero.push(p);
            }
        }

        let mut seen: BTreeSet<Poly> = zero.iter().cloned().collect();
        let mut next = zero;
        for (cp, pp) in &pos {
            for (cn, pn) in &neg {
                if next.len() >= 512 {
                    return false;
                }
                if let (Ok(sp), Ok(sn)) = (poly_scale(pp, *cn), poly_scale(pn, *cp)) {
                    if let Ok(comb) = poly_add(&sp, &sn) {
                        if comb.keys().all(|m| m.is_empty()) {
                            let c = comb.get(&Monomial::new()).copied().unwrap_or(0);
                            if c < 0 {
                                return true;
                            }
                        } else {
                            let norm = normalize_linear_poly(comb);
                            if seen.insert(norm.clone()) {
                                next.push(norm);
                            }
                        }
                    }
                }
            }
        }
        system = next;
    }

    for p in &system {
        if p.keys().all(|m| m.is_empty()) {
            let c = p.get(&Monomial::new()).copied().unwrap_or(0);
            if c < 0 {
                return true;
            }
        }
    }
    false
}

fn negated_expr_disjuncts(expr: &Expr) -> Option<Vec<Vec<Poly>>> {
    match &expr.kind {
        ExprKind::Binary {
            op: BinaryOp::And,
            left,
            right,
        } => {
            let mut out = negated_expr_disjuncts(left)?;
            out.extend(negated_expr_disjuncts(right)?);
            Some(out)
        }
        ExprKind::Binary {
            op: BinaryOp::Or,
            left,
            right,
        } => {
            let dl = negated_expr_disjuncts(left)?;
            let dr = negated_expr_disjuncts(right)?;
            if dl.len().saturating_mul(dr.len()) > 32 {
                return None;
            }
            let mut out = Vec::new();
            for lvec in &dl {
                for rvec in &dr {
                    let mut merged = lvec.clone();
                    merged.extend(rvec.iter().cloned());
                    out.push(merged);
                }
            }
            Some(out)
        }
        ExprKind::Binary { op, left, right } if op.is_comparison() => {
            let lp = expr_to_poly(left).ok()?;
            let rp = expr_to_poly(right).ok()?;
            let d = poly_sub(&lp, &rp).ok()?;
            if max_degree(&d) > 1 {
                return None;
            }
            let nd = poly_neg(&d).ok()?;
            match op {
                BinaryOp::Ge => Some(vec![vec![poly_sub(&nd, &poly_const(1)).ok()?]]),
                BinaryOp::Gt => Some(vec![vec![nd]]),
                BinaryOp::Le => Some(vec![vec![poly_sub(&d, &poly_const(1)).ok()?]]),
                BinaryOp::Lt => Some(vec![vec![d]]),
                BinaryOp::Ne => Some(vec![vec![d, nd]]),
                BinaryOp::Eq => Some(vec![
                    vec![poly_sub(&d, &poly_const(1)).ok()?],
                    vec![poly_sub(&nd, &poly_const(1)).ok()?],
                ]),
                _ => None,
            }
        }
        _ => None,
    }
}

pub fn check_cases_exhaustive_unbounded(
    givens: &[GivenBinding],
    preds: &[&Expr],
    branch_guards: &[Vec<&Expr>],
) -> bool {
    if branch_guards.is_empty() {
        return false;
    }
    if branch_guards.iter().any(|bg| bg.is_empty()) {
        return true;
    }

    let mut per_branch: Vec<Vec<Vec<Poly>>> = Vec::with_capacity(branch_guards.len());
    for bg in branch_guards {
        let mut disj = Vec::new();
        for &g in bg {
            match negated_expr_disjuncts(g) {
                Some(opts) => disj.extend(opts),
                None => return false,
            }
        }
        if disj.is_empty() {
            return false;
        }
        per_branch.push(disj);
    }

    let mut budget = 4_096usize;
    fn dfs(
        idx: usize,
        per_branch: &[Vec<Vec<Poly>>],
        ineqs: &mut Vec<Poly>,
        budget: &mut usize,
    ) -> bool {
        if *budget == 0 {
            return false;
        }
        if idx == per_branch.len() {
            *budget -= 1;
            return fourier_motzkin_unsat(ineqs.clone());
        }
        if idx > 0 {
            *budget -= 1;
            if fourier_motzkin_unsat(ineqs.clone()) {
                return true;
            }
        }
        for opt in &per_branch[idx] {
            let saved = ineqs.len();
            ineqs.extend(opt.iter().cloned());
            let ok = dfs(idx + 1, per_branch, ineqs, budget);
            ineqs.truncate(saved);
            if !ok {
                return false;
            }
        }
        true
    }

    let mut base = base_linear_ineqs(givens, preds);
    dfs(0, &per_branch, &mut base, &mut budget)
}

pub fn extract_zero_conjuncts<'a>(guards: &'a [Expr]) -> Option<Vec<&'a Expr>> {
    fn visit<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) -> bool {
        match &e.kind {
            ExprKind::Binary {
                op: BinaryOp::And,
                left,
                right,
            } => visit(left, out) && visit(right, out),
            ExprKind::Binary {
                op: BinaryOp::Eq,
                left,
                right,
            } => {
                if matches!(right.kind, ExprKind::IntLit(0)) {
                    out.push(left);
                    true
                } else if matches!(left.kind, ExprKind::IntLit(0)) {
                    out.push(right);
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }
    if guards.is_empty() {
        return None;
    }
    let mut out = Vec::new();
    for g in guards {
        if !visit(g, &mut out) {
            return None;
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

pub fn polys_up_to_sign_eq(a: &Expr, b: &Expr) -> bool {
    let (Ok(pa), Ok(pb)) = (expr_to_poly(a), expr_to_poly(b)) else {
        return false;
    };
    if pa == pb {
        return true;
    }
    poly_neg(&pa).ok().as_ref() == Some(&pb)
}

pub fn linear_dominates_nonneg(
    expr: &Expr,
    nz_expr: &Expr,
    givens: &[GivenBinding],
    preds: &[&Expr],
) -> bool {
    if !is_linearly_nonneg(expr, givens, preds) {
        return false;
    }
    if polys_up_to_sign_eq(expr, nz_expr) {
        return true;
    }
    if !is_linearly_nonneg(nz_expr, givens, preds) {
        return false;
    }
    let diff_expr = Expr {
        kind: ExprKind::Binary {
            op: BinaryOp::Sub,
            left: Box::new(expr.clone()),
            right: Box::new(nz_expr.clone()),
        },
        span: expr.span,
    };
    is_linearly_nonneg(&diff_expr, givens, preds)
}

pub fn cone_guaranteed_pos(
    expr: &Expr,
    nz_expr: &Expr,
    nonneg_vars: &BTreeSet<String>,
    givens: &[GivenBinding],
    preds: &[&Expr],
    defs: &HashMap<String, &DefDecl>,
) -> bool {
    if check_cone_nonneg(expr, nonneg_vars, givens, preds, defs).is_err() {
        return false;
    }
    if linear_dominates_nonneg(expr, nz_expr, givens, preds) {
        return true;
    }
    match &expr.kind {
        ExprKind::IntLit(v) => *v > 0,
        ExprKind::Var(_) => false,
        ExprKind::Binary {
            op: BinaryOp::Add,
            left,
            right,
        } => {
            check_cone_nonneg(left, nonneg_vars, givens, preds, defs).is_ok()
                && check_cone_nonneg(right, nonneg_vars, givens, preds, defs).is_ok()
                && (cone_guaranteed_pos(left, nz_expr, nonneg_vars, givens, preds, defs)
                    || cone_guaranteed_pos(right, nz_expr, nonneg_vars, givens, preds, defs))
        }
        ExprKind::Binary {
            op: BinaryOp::Mul,
            left,
            right,
        } => {
            if cone_guaranteed_pos(left, nz_expr, nonneg_vars, givens, preds, defs)
                && cone_guaranteed_pos(right, nz_expr, nonneg_vars, givens, preds, defs)
            {
                return true;
            }
            if let Ok(factors) = decompose_mul_factors(expr) {
                let all_paired_pos = factors.paired.iter().all(|(f, _)| {
                    polys_up_to_sign_eq(f, nz_expr)
                        || cone_guaranteed_pos(f, nz_expr, nonneg_vars, givens, preds, defs)
                });
                let all_odd_pos = factors
                    .odd
                    .iter()
                    .all(|r| cone_guaranteed_pos(r, nz_expr, nonneg_vars, givens, preds, defs));
                return all_paired_pos && all_odd_pos;
            }
            false
        }
        ExprKind::Binary {
            op: BinaryOp::Pow,
            left,
            right,
        } => {
            let Some(k) = eval_const_int(right) else {
                return false;
            };
            if k == 0 {
                true
            } else if k > 0 && k % 2 == 0 {
                polys_up_to_sign_eq(left, nz_expr)
                    || cone_guaranteed_pos(left, nz_expr, nonneg_vars, givens, preds, defs)
            } else if k > 0 {
                cone_guaranteed_pos(left, nz_expr, nonneg_vars, givens, preds, defs)
            } else {
                false
            }
        }
        _ => false,
    }
}

pub fn expr_mentions_var(expr: &Expr, var: &str) -> bool {
    match &expr.kind {
        ExprKind::IntLit(_) | ExprKind::BoolLit(_) => false,
        ExprKind::Var(name) => name == var,
        ExprKind::ListLit(items) => items.iter().any(|e| expr_mentions_var(e, var)),
        ExprKind::Unary { expr, .. } => expr_mentions_var(expr, var),
        ExprKind::Binary { left, right, .. } => {
            expr_mentions_var(left, var) || expr_mentions_var(right, var)
        }
        ExprKind::Call { args, .. } => args.iter().any(|a| expr_mentions_var(a, var)),
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            expr_mentions_var(cond, var)
                || expr_mentions_var(then_branch, var)
                || expr_mentions_var(else_branch, var)
        }
    }
}

pub fn swap_vars_in_expr(expr: &Expr, a: &str, b: &str) -> Expr {
    let mut map = HashMap::new();
    map.insert(a.to_string(), b.to_string());
    map.insert(b.to_string(), a.to_string());
    rename_vars_in_expr(expr, &map)
}

pub fn rename_vars_in_expr(expr: &Expr, map: &HashMap<String, String>) -> Expr {
    let kind = match &expr.kind {
        ExprKind::IntLit(v) => ExprKind::IntLit(*v),
        ExprKind::BoolLit(b) => ExprKind::BoolLit(*b),
        ExprKind::Var(name) => ExprKind::Var(map.get(name).cloned().unwrap_or_else(|| name.clone())),
        ExprKind::ListLit(items) => {
            ExprKind::ListLit(items.iter().map(|e| rename_vars_in_expr(e, map)).collect())
        }
        ExprKind::Unary { op, expr: inner } => ExprKind::Unary {
            op: *op,
            expr: Box::new(rename_vars_in_expr(inner, map)),
        },
        ExprKind::Binary { op, left, right } => ExprKind::Binary {
            op: *op,
            left: Box::new(rename_vars_in_expr(left, map)),
            right: Box::new(rename_vars_in_expr(right, map)),
        },
        ExprKind::Call {
            name,
            name_span,
            args,
        } => ExprKind::Call {
            name: name.clone(),
            name_span: *name_span,
            args: args.iter().map(|a| rename_vars_in_expr(a, map)).collect(),
        },
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => ExprKind::If {
            cond: Box::new(rename_vars_in_expr(cond, map)),
            then_branch: Box::new(rename_vars_in_expr(then_branch, map)),
            else_branch: Box::new(rename_vars_in_expr(else_branch, map)),
        },
    };
    Expr {
        kind,
        span: expr.span,
    }
}

pub fn subst_exprs_in_expr(expr: &Expr, map: &HashMap<String, Expr>) -> Expr {
    if let ExprKind::Var(name) = &expr.kind {
        if let Some(rep) = map.get(name) {
            return rep.clone();
        }
    }
    let kind = match &expr.kind {
        ExprKind::IntLit(v) => ExprKind::IntLit(*v),
        ExprKind::BoolLit(b) => ExprKind::BoolLit(*b),
        ExprKind::Var(name) => ExprKind::Var(name.clone()),
        ExprKind::ListLit(items) => {
            ExprKind::ListLit(items.iter().map(|e| subst_exprs_in_expr(e, map)).collect())
        }
        ExprKind::Unary { op, expr: inner } => ExprKind::Unary {
            op: *op,
            expr: Box::new(subst_exprs_in_expr(inner, map)),
        },
        ExprKind::Binary { op, left, right } => ExprKind::Binary {
            op: *op,
            left: Box::new(subst_exprs_in_expr(left, map)),
            right: Box::new(subst_exprs_in_expr(right, map)),
        },
        ExprKind::Call {
            name,
            name_span,
            args,
        } => ExprKind::Call {
            name: name.clone(),
            name_span: *name_span,
            args: args.iter().map(|a| subst_exprs_in_expr(a, map)).collect(),
        },
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => ExprKind::If {
            cond: Box::new(subst_exprs_in_expr(cond, map)),
            then_branch: Box::new(subst_exprs_in_expr(then_branch, map)),
            else_branch: Box::new(subst_exprs_in_expr(else_branch, map)),
        },
    };
    Expr {
        kind,
        span: expr.span,
    }
}

#[derive(Debug, Clone)]
pub struct FromPolyTerm<'a> {
    pub claim_idx: usize,
    pub weight: i128,
    pub lhs: &'a Expr,
    pub rhs: &'a Expr,
    pub strict: bool,
}

#[derive(Debug, Clone)]
pub struct FromPolyCombination<'a> {
    pub denom: i128,
    pub goal_lhs: &'a Expr,
    pub goal_rhs: &'a Expr,
    pub goal_strict: bool,
    pub terms: Vec<FromPolyTerm<'a>>,
    pub const_slack: i128,
}

fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    if a == 0 { 1 } else { a }
}

fn lcm_i128(a: i128, b: i128) -> Option<i128> {
    if a == 0 || b == 0 {
        return Some(0);
    }
    let g = gcd_i128(a, b);
    (a.abs() / g).checked_mul(b.abs())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rat {
    num: i128,
    den: i128,
}

impl Rat {
    fn from_int(v: i128) -> Self {
        Self { num: v, den: 1 }
    }

    fn new(mut num: i128, mut den: i128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        if den < 0 {
            num = num.checked_neg()?;
            den = den.checked_neg()?;
        }
        if num == 0 {
            return Some(Self { num: 0, den: 1 });
        }
        let g = gcd_i128(num, den);
        Some(Self {
            num: num / g,
            den: den / g,
        })
    }

    fn is_zero(self) -> bool {
        self.num == 0
    }

    fn sub(self, rhs: Self) -> Option<Self> {
        let g = gcd_i128(self.den, rhs.den);
        let a = self.num.checked_mul(rhs.den / g)?;
        let b = rhs.num.checked_mul(self.den / g)?;
        let den = (self.den / g).checked_mul(rhs.den)?;
        Self::new(a.checked_sub(b)?, den)
    }

    fn mul(self, rhs: Self) -> Option<Self> {
        let g1 = gcd_i128(self.num, rhs.den);
        let g2 = gcd_i128(rhs.num, self.den);
        let num = (self.num / g1).checked_mul(rhs.num / g2)?;
        let den = (self.den / g2).checked_mul(rhs.den / g1)?;
        Self::new(num, den)
    }

    fn div(self, rhs: Self) -> Option<Self> {
        if rhs.num == 0 {
            return None;
        }
        self.mul(Self {
            num: rhs.den,
            den: rhs.num,
        })
    }
}

fn extract_oriented_ineq(expr: &Expr) -> Option<(&Expr, &Expr, bool)> {
    match &expr.kind {
        ExprKind::Binary { op, left, right } => match op {
            BinaryOp::Ge => Some((left.as_ref(), right.as_ref(), false)),
            BinaryOp::Le => Some((right.as_ref(), left.as_ref(), false)),
            BinaryOp::Gt => Some((left.as_ref(), right.as_ref(), true)),
            BinaryOp::Lt => Some((right.as_ref(), left.as_ref(), true)),
            _ => None,
        },
        _ => None,
    }
}

fn collect_claim_ineqs<'a>(
    claim_idx: usize,
    expr: &'a Expr,
    out: &mut Vec<(usize, &'a Expr, &'a Expr, bool)>,
) {
    if let ExprKind::Binary {
        op: BinaryOp::And,
        left,
        right,
    } = &expr.kind
    {
        collect_claim_ineqs(claim_idx, left, out);
        collect_claim_ineqs(claim_idx, right, out);
    } else if let Some((lhs, rhs, strict)) = extract_oriented_ineq(expr) {
        out.push((claim_idx, lhs, rhs, strict));
    }
}

fn verify_poly_combination(
    denom: i128,
    weights: &[i128],
    goal_poly: &Poly,
    goal_strict: bool,
    claim_polys: &[(Poly, bool)],
    eqs: &[EqRule],
) -> Option<i128> {
    if denom <= 0 || weights.len() != claim_polys.len() {
        return None;
    }
    if weights.iter().any(|&w| w < 0) {
        return None;
    }
    let lhs_scaled = poly_scale(goal_poly, denom).ok()?;
    let mut rhs_sum = Poly::new();
    let mut any_strict = false;
    for (&w, (cp, c_strict)) in weights.iter().zip(claim_polys.iter()) {
        if w == 0 {
            continue;
        }
        if *c_strict {
            any_strict = true;
        }
        let scaled = poly_scale(cp, w).ok()?;
        rhs_sum = poly_add(&rhs_sum, &scaled).ok()?;
    }
    let diff = reduce_poly_modulo(poly_sub(&lhs_scaled, &rhs_sum).ok()?, eqs, true);
    let const_key = Monomial::new();
    if diff.len() > 1 || (diff.len() == 1 && !diff.contains_key(&const_key)) {
        return None;
    }
    let slack = *diff.get(&const_key).unwrap_or(&0);
    if slack < 0 {
        return None;
    }
    if goal_strict && slack == 0 && !any_strict {
        return None;
    }
    Some(slack)
}

fn solve_nonneg_weights_rref(
    goal_poly: &Poly,
    claim_polys: &[(Poly, bool)],
) -> Option<(i128, Vec<i128>)> {
    let m = claim_polys.len();
    if m == 0 || m > 16 {
        return None;
    }
    let mut monos: BTreeSet<Monomial> = BTreeSet::new();
    for k in goal_poly.keys() {
        if !k.is_empty() {
            monos.insert(k.clone());
        }
    }
    for (cp, _) in claim_polys {
        for k in cp.keys() {
            if !k.is_empty() {
                monos.insert(k.clone());
            }
        }
    }
    if monos.is_empty() {
        return Some((1, vec![0; m]));
    }
    let mono_list: Vec<Monomial> = monos.into_iter().collect();
    let rows = mono_list.len();
    let mut mat: Vec<Vec<Rat>> = Vec::with_capacity(rows);
    for mono in &mono_list {
        let mut row = Vec::with_capacity(m + 1);
        for (cp, _) in claim_polys {
            row.push(Rat::from_int(*cp.get(mono).unwrap_or(&0)));
        }
        row.push(Rat::from_int(*goal_poly.get(mono).unwrap_or(&0)));
        mat.push(row);
    }

    let mut pivot_cols: Vec<usize> = Vec::new();
    let mut r = 0usize;
    for c in 0..m {
        if r >= rows {
            break;
        }
        let Some(piv) = (r..rows).find(|&i| !mat[i][c].is_zero()) else {
            continue;
        };
        mat.swap(r, piv);
        let pv = mat[r][c];
        for j in c..=m {
            mat[r][j] = mat[r][j].div(pv)?;
        }
        for i in 0..rows {
            if i == r || mat[i][c].is_zero() {
                continue;
            }
            let factor = mat[i][c];
            for j in c..=m {
                let prod = factor.mul(mat[r][j])?;
                mat[i][j] = mat[i][j].sub(prod)?;
            }
        }
        pivot_cols.push(c);
        r += 1;
    }

    for row in mat.iter().skip(r) {
        if !row[m].is_zero() {
            return None;
        }
    }

    let mut sol = vec![Rat::from_int(0); m];
    for (row_idx, &col) in pivot_cols.iter().enumerate() {
        let val = mat[row_idx][m];
        if val.num < 0 {
            return None;
        }
        sol[col] = val;
    }

    let mut denom: i128 = 1;
    for v in &sol {
        denom = lcm_i128(denom, v.den)?;
    }
    if denom <= 0 {
        return None;
    }
    let mut int_weights = Vec::with_capacity(m);
    for v in &sol {
        let scale = denom / v.den;
        int_weights.push(v.num.checked_mul(scale)?);
    }
    Some((denom, int_weights))
}

/// Find a non-negative integer combination `denom * (goal_lhs - goal_rhs) = sum(w_i * (c_lhs_i - c_rhs_i)) + const_slack`
/// proving a polynomial inequality conjunct from cited unconditional claims.
pub fn find_from_poly_combination<'a>(
    goal: &'a Expr,
    claim_goals: &[&'a Expr],
    givens: &[GivenBinding],
    preds: &[&Expr],
) -> Option<FromPolyCombination<'a>> {
    let (goal_lhs, goal_rhs, goal_strict) = extract_oriented_ineq(goal)?;
    let mut raw_claims: Vec<(usize, &'a Expr, &'a Expr, bool)> = Vec::new();
    for (idx, cg) in claim_goals.iter().enumerate() {
        collect_claim_ineqs(idx, cg, &mut raw_claims);
    }
    if raw_claims.is_empty() {
        return None;
    }

    let mut eqs = collect_equality_polys(preds);
    eqs.extend(collect_implied_zero_eqs(givens, preds));

    let goal_poly = reduce_poly_modulo(
        poly_sub(&expr_to_poly(goal_lhs).ok()?, &expr_to_poly(goal_rhs).ok()?).ok()?,
        &eqs,
        true,
    );

    let mut claim_polys: Vec<(Poly, bool)> = Vec::with_capacity(raw_claims.len());
    for &(_, lhs, rhs, strict) in &raw_claims {
        let cp = reduce_poly_modulo(
            poly_sub(&expr_to_poly(lhs).ok()?, &expr_to_poly(rhs).ok()?).ok()?,
            &eqs,
            true,
        );
        claim_polys.push((cp, strict));
    }

    let build_result = |denom: i128, weights: Vec<i128>, const_slack: i128| -> FromPolyCombination<'a> {
        let mut terms = Vec::new();
        for (&w, &(claim_idx, lhs, rhs, strict)) in weights.iter().zip(raw_claims.iter()) {
            if w > 0 {
                terms.push(FromPolyTerm {
                    claim_idx,
                    weight: w,
                    lhs,
                    rhs,
                    strict,
                });
            }
        }
        FromPolyCombination {
            denom,
            goal_lhs,
            goal_rhs,
            goal_strict,
            terms,
            const_slack,
        }
    };

    // Fast path 1: direct sum of all cited inequality claims (weights = 1).
    let ones = vec![1i128; claim_polys.len()];
    if let Some(slack) = verify_poly_combination(1, &ones, &goal_poly, goal_strict, &claim_polys, &eqs)
    {
        return Some(build_result(1, ones, slack));
    }

    // Fast path 2: single-claim positive rational scaling.
    for (i, (cp, _)) in claim_polys.iter().enumerate() {
        if let Some((mono, &a)) = cp.iter().find(|(m, &c)| !m.is_empty() && c != 0) {
            let b = *goal_poly.get(mono).unwrap_or(&0);
            if b != 0 && a.signum() == b.signum() {
                let g = gcd_i128(a, b);
                let denom = a.abs() / g;
                let weight = b.abs() / g;
                let mut ws = vec![0i128; claim_polys.len()];
                ws[i] = weight;
                if let Some(slack) =
                    verify_poly_combination(denom, &ws, &goal_poly, goal_strict, &claim_polys, &eqs)
                {
                    return Some(build_result(denom, ws, slack));
                }
            }
        }
    }

    // General path: exact rational Gauss-Jordan RREF over non-constant monomials.
    if let Some((denom, ws)) = solve_nonneg_weights_rref(&goal_poly, &claim_polys) {
        if let Some(slack) =
            verify_poly_combination(denom, &ws, &goal_poly, goal_strict, &claim_polys, &eqs)
        {
            return Some(build_result(denom, ws, slack));
        }
    }

    None
}
