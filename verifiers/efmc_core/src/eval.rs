use std::collections::{BTreeMap, HashMap};

use crate::ast::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Int(i128),
    Bool(bool),
    ListInt(Vec<i128>),
}

impl Value {
    pub fn display(&self) -> String {
        match self {
            Value::Int(v) => v.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::ListInt(xs) => {
                let parts: Vec<String> = xs.iter().map(|v| v.to_string()).collect();
                format!("[{}]", parts.join(", "))
            }
        }
    }

    pub fn as_int(&self) -> Result<i128, String> {
        match self {
            Value::Int(v) => Ok(*v),
            other => Err(format!("expected Int, found {}", other.display())),
        }
    }

    pub fn as_bool(&self) -> Result<bool, String> {
        match self {
            Value::Bool(b) => Ok(*b),
            other => Err(format!("expected Bool, found {}", other.display())),
        }
    }

    pub fn as_list(&self) -> Result<&[i128], String> {
        match self {
            Value::ListInt(xs) => Ok(xs),
            other => Err(format!("expected ListInt, found {}", other.display())),
        }
    }
}

#[derive(Debug, Clone)]
pub enum EvalError {
    Overflow,
    Runtime(String),
}

pub fn builtin_signatures() -> &'static [(&'static str, &'static [Type], Type)] {
    &[
        ("len", &[Type::ListInt], Type::Nat),
        ("sum_list", &[Type::ListInt], Type::Int),
        ("min_elem", &[Type::ListInt], Type::Int),
        ("max_elem", &[Type::ListInt], Type::Int),
        ("nth", &[Type::ListInt, Type::Int], Type::Int),
        ("dot_list", &[Type::ListInt, Type::ListInt], Type::Int),
        ("mul_list", &[Type::ListInt, Type::ListInt], Type::ListInt),
        ("scale_list", &[Type::Int, Type::ListInt], Type::ListInt),
        ("all_le_list", &[Type::ListInt, Type::ListInt], Type::Bool),
        ("in_range", &[Type::ListInt, Type::Int, Type::Int], Type::Bool),
        ("is_strictly_increasing", &[Type::ListInt], Type::Bool),
        ("is_sidon", &[Type::ListInt], Type::Bool),
        ("is_sum_free", &[Type::ListInt], Type::Bool),
    ]
}

pub fn find_sidon_collision(xs: &[i128]) -> Option<String> {
    for pair in xs.windows(2) {
        if pair[0] >= pair[1] {
            return Some(format!(
                "sequence is not strictly increasing: {} >= {}",
                pair[0], pair[1]
            ));
        }
    }
    let mut sums: HashMap<i128, (i128, i128)> = HashMap::new();
    for i in 0..xs.len() {
        for j in i..xs.len() {
            let s = xs[i].checked_add(xs[j])?;
            if let Some(&(a, b)) = sums.get(&s) {
                return Some(format!(
                    "{} + {} == {} + {} == {}",
                    a, b, xs[i], xs[j], s
                ));
            }
            sums.insert(s, (xs[i], xs[j]));
        }
    }
    None
}

pub fn find_sum_free_collision(xs: &[i128]) -> Option<String> {
    for pair in xs.windows(2) {
        if pair[0] >= pair[1] {
            return Some(format!(
                "sequence is not strictly increasing: {} >= {}",
                pair[0], pair[1]
            ));
        }
    }
    for &a in xs {
        for &b in xs {
            if let Some(s) = a.checked_add(b) {
                if xs.binary_search(&s).is_ok() {
                    return Some(format!("{} + {} == {} all lie in sequence", a, b, s));
                }
            }
        }
    }
    None
}

pub fn eval_expr(
    expr: &Expr,
    env: &BTreeMap<String, Value>,
    defs: &HashMap<String, &DefDecl>,
    depth: usize,
) -> Result<Value, EvalError> {
    if depth > 80 {
        return Err(EvalError::Runtime(
            "recursion depth exceeded 80".to_string(),
        ));
    }

    match &expr.kind {
        ExprKind::IntLit(v) => Ok(Value::Int(*v)),
        ExprKind::BoolLit(b) => Ok(Value::Bool(*b)),
        ExprKind::Var(name) => env
            .get(name)
            .cloned()
            .ok_or_else(|| EvalError::Runtime(format!("unbound variable `{}`", name))),
        ExprKind::ListLit(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                let v = eval_expr(item, env, defs, depth + 1)?
                    .as_int()
                    .map_err(EvalError::Runtime)?;
                out.push(v);
            }
            Ok(Value::ListInt(out))
        }
        ExprKind::Unary { op, expr } => {
            let v = eval_expr(expr, env, defs, depth + 1)?;
            match op {
                UnaryOp::Neg => {
                    let n = v.as_int().map_err(EvalError::Runtime)?;
                    Ok(Value::Int(n.checked_neg().ok_or(EvalError::Overflow)?))
                }
                UnaryOp::Not => {
                    let b = v.as_bool().map_err(EvalError::Runtime)?;
                    Ok(Value::Bool(!b))
                }
            }
        }
        ExprKind::Binary { op, left, right } => match op {
            BinaryOp::And => {
                let l = eval_expr(left, env, defs, depth + 1)?
                    .as_bool()
                    .map_err(EvalError::Runtime)?;
                if !l {
                    return Ok(Value::Bool(false));
                }
                let r = eval_expr(right, env, defs, depth + 1)?
                    .as_bool()
                    .map_err(EvalError::Runtime)?;
                Ok(Value::Bool(r))
            }
            BinaryOp::Or => {
                let l = eval_expr(left, env, defs, depth + 1)?
                    .as_bool()
                    .map_err(EvalError::Runtime)?;
                if l {
                    return Ok(Value::Bool(true));
                }
                let r = eval_expr(right, env, defs, depth + 1)?
                    .as_bool()
                    .map_err(EvalError::Runtime)?;
                Ok(Value::Bool(r))
            }
            BinaryOp::Implies => {
                let l = eval_expr(left, env, defs, depth + 1)?
                    .as_bool()
                    .map_err(EvalError::Runtime)?;
                if !l {
                    return Ok(Value::Bool(true));
                }
                let r = eval_expr(right, env, defs, depth + 1)?
                    .as_bool()
                    .map_err(EvalError::Runtime)?;
                Ok(Value::Bool(r))
            }
            _ => {
                let lv = eval_expr(left, env, defs, depth + 1)?;
                let rv = eval_expr(right, env, defs, depth + 1)?;
                match op {
                    BinaryOp::Eq => Ok(Value::Bool(lv == rv)),
                    BinaryOp::Ne => Ok(Value::Bool(lv != rv)),
                    _ => {
                        let a = lv.as_int().map_err(EvalError::Runtime)?;
                        let b = rv.as_int().map_err(EvalError::Runtime)?;
                        let res = match op {
                            BinaryOp::Add => Value::Int(a.checked_add(b).ok_or(EvalError::Overflow)?),
                            BinaryOp::Sub => Value::Int(a.checked_sub(b).ok_or(EvalError::Overflow)?),
                            BinaryOp::Mul => Value::Int(a.checked_mul(b).ok_or(EvalError::Overflow)?),
                            BinaryOp::Div => {
                                if b == 0 {
                                    return Err(EvalError::Runtime("division by zero".to_string()));
                                }
                                Value::Int(a.checked_div(b).ok_or(EvalError::Overflow)?)
                            }
                            BinaryOp::Mod => {
                                if b == 0 {
                                    return Err(EvalError::Runtime("modulo by zero".to_string()));
                                }
                                Value::Int(a.checked_rem(b).ok_or(EvalError::Overflow)?)
                            }
                            BinaryOp::Pow => {
                                if b < 0 {
                                    return Err(EvalError::Runtime(
                                        "negative exponent in integer power".to_string(),
                                    ));
                                }
                                let exp = u32::try_from(b).map_err(|_| EvalError::Overflow)?;
                                Value::Int(a.checked_pow(exp).ok_or(EvalError::Overflow)?)
                            }
                            BinaryOp::Lt => Value::Bool(a < b),
                            BinaryOp::Le => Value::Bool(a <= b),
                            BinaryOp::Gt => Value::Bool(a > b),
                            BinaryOp::Ge => Value::Bool(a >= b),
                            _ => unreachable!(),
                        };
                        Ok(res)
                    }
                }
            }
        },
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            let c = eval_expr(cond, env, defs, depth + 1)?
                .as_bool()
                .map_err(EvalError::Runtime)?;
            if c {
                eval_expr(then_branch, env, defs, depth + 1)
            } else {
                eval_expr(else_branch, env, defs, depth + 1)
            }
        }
        ExprKind::Call { name, args, .. } => {
            let mut vals = Vec::with_capacity(args.len());
            for a in args {
                vals.push(eval_expr(a, env, defs, depth + 1)?);
            }
            match name.as_str() {
                "len" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    Ok(Value::Int(xs.len() as i128))
                }
                "sum_list" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    let mut acc: i128 = 0;
                    for &x in xs {
                        acc = acc.checked_add(x).ok_or(EvalError::Overflow)?;
                    }
                    Ok(Value::Int(acc))
                }
                "min_elem" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    let m = xs
                        .iter()
                        .copied()
                        .min()
                        .ok_or_else(|| EvalError::Runtime("min_elem on empty list".to_string()))?;
                    Ok(Value::Int(m))
                }
                "max_elem" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    let m = xs
                        .iter()
                        .copied()
                        .max()
                        .ok_or_else(|| EvalError::Runtime("max_elem on empty list".to_string()))?;
                    Ok(Value::Int(m))
                }
                "nth" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    let idx = vals[1].as_int().map_err(EvalError::Runtime)?;
                    if idx < 0 || (idx as usize) >= xs.len() {
                        return Err(EvalError::Runtime(format!(
                            "nth index {} out of bounds for list of length {}",
                            idx,
                            xs.len()
                        )));
                    }
                    Ok(Value::Int(xs[idx as usize]))
                }
                "dot_list" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    let ys = vals[1].as_list().map_err(EvalError::Runtime)?;
                    if xs.len() != ys.len() {
                        return Err(EvalError::Runtime(format!(
                            "dot_list length mismatch: {} vs {}",
                            xs.len(),
                            ys.len()
                        )));
                    }
                    let mut acc: i128 = 0;
                    for (&x, &y) in xs.iter().zip(ys.iter()) {
                        let prod = x.checked_mul(y).ok_or(EvalError::Overflow)?;
                        acc = acc.checked_add(prod).ok_or(EvalError::Overflow)?;
                    }
                    Ok(Value::Int(acc))
                }
                "mul_list" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    let ys = vals[1].as_list().map_err(EvalError::Runtime)?;
                    if xs.len() != ys.len() {
                        return Err(EvalError::Runtime(format!(
                            "mul_list length mismatch: {} vs {}",
                            xs.len(),
                            ys.len()
                        )));
                    }
                    let mut out = Vec::with_capacity(xs.len());
                    for (&x, &y) in xs.iter().zip(ys.iter()) {
                        out.push(x.checked_mul(y).ok_or(EvalError::Overflow)?);
                    }
                    Ok(Value::ListInt(out))
                }
                "scale_list" => {
                    let k = vals[0].as_int().map_err(EvalError::Runtime)?;
                    let xs = vals[1].as_list().map_err(EvalError::Runtime)?;
                    let mut out = Vec::with_capacity(xs.len());
                    for &x in xs {
                        out.push(k.checked_mul(x).ok_or(EvalError::Overflow)?);
                    }
                    Ok(Value::ListInt(out))
                }
                "all_le_list" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    let ys = vals[1].as_list().map_err(EvalError::Runtime)?;
                    if xs.len() != ys.len() {
                        return Ok(Value::Bool(false));
                    }
                    Ok(Value::Bool(xs.iter().zip(ys.iter()).all(|(&x, &y)| x <= y)))
                }
                "in_range" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    let lo = vals[1].as_int().map_err(EvalError::Runtime)?;
                    let hi = vals[2].as_int().map_err(EvalError::Runtime)?;
                    Ok(Value::Bool(xs.iter().all(|&x| x >= lo && x <= hi)))
                }
                "is_strictly_increasing" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    Ok(Value::Bool(xs.windows(2).all(|w| w[0] < w[1])))
                }
                "is_sidon" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    Ok(Value::Bool(find_sidon_collision(xs).is_none()))
                }
                "is_sum_free" => {
                    let xs = vals[0].as_list().map_err(EvalError::Runtime)?;
                    Ok(Value::Bool(find_sum_free_collision(xs).is_none()))
                }
                _ => {
                    let def = defs
                        .get(name)
                        .ok_or_else(|| EvalError::Runtime(format!("unknown function `{}`", name)))?;
                    if def.params.len() != vals.len() {
                        return Err(EvalError::Runtime(format!(
                            "`{}` expects {} args, got {}",
                            name,
                            def.params.len(),
                            vals.len()
                        )));
                    }
                    let mut child_env = BTreeMap::new();
                    for ((pname, pty, _), val) in def.params.iter().zip(vals.into_iter()) {
                        if matches!(pty, Type::Nat) {
                            if let Value::Int(n) = val {
                                if n < 0 {
                                    return Err(EvalError::Runtime(format!(
                                        "Nat argument `{}` cannot be negative ({})",
                                        pname, n
                                    )));
                                }
                            }
                        }
                        child_env.insert(pname.clone(), val);
                    }
                    eval_expr(&def.body, &child_env, defs, depth + 1)
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProbeOutcome {
    pub tested: usize,
    pub assumption_hits: usize,
    pub counterexample: Option<Counterexample>,
}

#[derive(Debug, Clone)]
pub struct Counterexample {
    pub assignment: Vec<(String, String)>,
    pub detail: Option<String>,
}

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    fn gen_range(&mut self, lo: i128, hi: i128) -> i128 {
        if hi <= lo {
            return lo;
        }
        let span = (hi - lo + 1) as u64;
        lo + (self.next_u64() % span) as i128
    }
}

fn collect_constants(expr: &Expr, out: &mut Vec<i128>) {
    match &expr.kind {
        ExprKind::IntLit(v) => out.push(*v),
        ExprKind::Unary { expr, .. } => collect_constants(expr, out),
        ExprKind::Binary { left, right, .. } => {
            collect_constants(left, out);
            collect_constants(right, out);
        }
        ExprKind::Call { args, .. } | ExprKind::ListLit(args) => {
            for a in args {
                collect_constants(a, out);
            }
        }
        ExprKind::If {
            cond,
            then_branch,
            else_branch,
        } => {
            collect_constants(cond, out);
            collect_constants(then_branch, out);
            collect_constants(else_branch, out);
        }
        ExprKind::BoolLit(_) | ExprKind::Var(_) => {}
    }
}

pub fn infer_var_bounds(var: &str, ty: Type, preds: &[&Expr]) -> (Option<i128>, Option<i128>) {
    let mut lo: Option<i128> = if matches!(ty, Type::Nat) {
        Some(0)
    } else {
        None
    };
    let mut hi: Option<i128> = None;

    fn visit(var: &str, expr: &Expr, lo: &mut Option<i128>, hi: &mut Option<i128>) {
        match &expr.kind {
            ExprKind::Binary {
                op: BinaryOp::And,
                left,
                right,
            } => {
                visit(var, left, lo, hi);
                visit(var, right, lo, hi);
            }
            ExprKind::Binary { op, left, right } if op.is_comparison() => {
                if let ExprKind::Var(name) = &left.kind {
                    if name == var {
                        if let ExprKind::IntLit(c) = right.kind {
                            match op {
                                BinaryOp::Eq => {
                                    *lo = Some(lo.map_or(c, |x| x.max(c)));
                                    *hi = Some(hi.map_or(c, |x| x.min(c)));
                                }
                                BinaryOp::Ge => *lo = Some(lo.map_or(c, |x| x.max(c))),
                                BinaryOp::Gt => *lo = Some(lo.map_or(c + 1, |x| x.max(c + 1))),
                                BinaryOp::Le => *hi = Some(hi.map_or(c, |x| x.min(c))),
                                BinaryOp::Lt => *hi = Some(hi.map_or(c - 1, |x| x.min(c - 1))),
                                _ => {}
                            }
                        }
                    }
                }
                if let ExprKind::Var(name) = &right.kind {
                    if name == var {
                        if let ExprKind::IntLit(c) = left.kind {
                            match op {
                                BinaryOp::Eq => {
                                    *lo = Some(lo.map_or(c, |x| x.max(c)));
                                    *hi = Some(hi.map_or(c, |x| x.min(c)));
                                }
                                BinaryOp::Le => *lo = Some(lo.map_or(c, |x| x.max(c))),
                                BinaryOp::Lt => *lo = Some(lo.map_or(c + 1, |x| x.max(c + 1))),
                                BinaryOp::Ge => *hi = Some(hi.map_or(c, |x| x.min(c))),
                                BinaryOp::Gt => *hi = Some(hi.map_or(c - 1, |x| x.min(c - 1))),
                                _ => {}
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    for p in preds {
        visit(var, p, &mut lo, &mut hi);
    }
    (lo, hi)
}

pub fn infer_finite_domain(
    givens: &[GivenBinding],
    guards: &[&Expr],
    limit: usize,
) -> Option<Vec<BTreeMap<String, Value>>> {
    if givens.is_empty() {
        return Some(vec![BTreeMap::new()]);
    }
    let mut domains: Vec<(String, Vec<Value>)> = Vec::new();
    let mut total: usize = 1;
    for g in givens {
        let vals: Vec<Value> = match g.ty {
            Type::Bool => vec![Value::Bool(false), Value::Bool(true)],
            Type::Nat | Type::Int => {
                let (lo_opt, hi_opt) = infer_var_bounds(&g.name, g.ty, guards);
                let lo = lo_opt?;
                let hi = hi_opt?;
                if hi < lo {
                    Vec::new()
                } else {
                    let count = usize::try_from(hi - lo + 1).ok()?;
                    if count > limit {
                        return None;
                    }
                    (lo..=hi).map(Value::Int).collect()
                }
            }
            Type::ListInt => return None,
        };
        total = total.checked_mul(vals.len().max(1))?;
        if total > limit {
            return None;
        }
        domains.push((g.name.clone(), vals));
    }

    let mut envs = vec![BTreeMap::new()];
    for (name, vals) in domains {
        if vals.is_empty() {
            return Some(Vec::new());
        }
        let mut next = Vec::with_capacity(envs.len() * vals.len());
        for e in &envs {
            for v in &vals {
                let mut cloned = e.clone();
                cloned.insert(name.clone(), v.clone());
                next.push(cloned);
            }
        }
        envs = next;
    }
    Some(envs)
}

fn extract_affine_expr(
    expr: &Expr,
    witness_env: &BTreeMap<String, Value>,
) -> Option<(BTreeMap<String, i128>, i128)> {
    match &expr.kind {
        ExprKind::IntLit(v) => Some((BTreeMap::new(), *v)),
        ExprKind::Var(name) => {
            if let Some(Value::Int(w)) = witness_env.get(name) {
                Some((BTreeMap::new(), *w))
            } else {
                let mut m = BTreeMap::new();
                m.insert(name.clone(), 1);
                Some((m, 0))
            }
        }
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr: inner,
        } => {
            let (mut m, c) = extract_affine_expr(inner, witness_env)?;
            for v in m.values_mut() {
                *v = v.checked_neg()?;
            }
            Some((m, c.checked_neg()?))
        }
        ExprKind::Binary { op, left, right } => match op {
            BinaryOp::Add => {
                let (mut lm, lc) = extract_affine_expr(left, witness_env)?;
                let (rm, rc) = extract_affine_expr(right, witness_env)?;
                for (k, v) in rm {
                    let entry = lm.entry(k).or_insert(0);
                    *entry = entry.checked_add(v)?;
                }
                lm.retain(|_, v| *v != 0);
                Some((lm, lc.checked_add(rc)?))
            }
            BinaryOp::Sub => {
                let (mut lm, lc) = extract_affine_expr(left, witness_env)?;
                let (rm, rc) = extract_affine_expr(right, witness_env)?;
                for (k, v) in rm {
                    let entry = lm.entry(k).or_insert(0);
                    *entry = entry.checked_sub(v)?;
                }
                lm.retain(|_, v| *v != 0);
                Some((lm, lc.checked_sub(rc)?))
            }
            BinaryOp::Mul => {
                let (mut lm, lc) = extract_affine_expr(left, witness_env)?;
                let (mut rm, rc) = extract_affine_expr(right, witness_env)?;
                if lm.is_empty() {
                    for v in rm.values_mut() {
                        *v = v.checked_mul(lc)?;
                    }
                    rm.retain(|_, v| *v != 0);
                    Some((rm, lc.checked_mul(rc)?))
                } else if rm.is_empty() {
                    for v in lm.values_mut() {
                        *v = v.checked_mul(rc)?;
                    }
                    lm.retain(|_, v| *v != 0);
                    Some((lm, lc.checked_mul(rc)?))
                } else {
                    None
                }
            }
            _ => None,
        },
        _ => None,
    }
}

fn collect_linear_equalities(
    preds: &[&Expr],
    witness_env: &BTreeMap<String, Value>,
) -> Vec<(BTreeMap<String, i128>, i128)> {
    fn visit(
        e: &Expr,
        witness_env: &BTreeMap<String, Value>,
        out: &mut Vec<(BTreeMap<String, i128>, i128)>,
    ) {
        if let ExprKind::Binary { op, left, right } = &e.kind {
            match op {
                BinaryOp::And => {
                    visit(left, witness_env, out);
                    visit(right, witness_env, out);
                }
                BinaryOp::Eq => {
                    if let (Some((mut lm, lc)), Some((rm, rc))) = (
                        extract_affine_expr(left, witness_env),
                        extract_affine_expr(right, witness_env),
                    ) {
                        for (k, v) in rm {
                            let entry = lm.entry(k).or_insert(0);
                            if let Some(nv) = entry.checked_sub(v) {
                                *entry = nv;
                            } else {
                                return;
                            }
                        }
                        lm.retain(|_, v| *v != 0);
                        if !lm.is_empty() {
                            if let Some(nc) = lc.checked_sub(rc) {
                                out.push((lm, nc));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    for p in preds {
        visit(p, witness_env, &mut out);
    }
    out
}

type LinearPivot = (String, i128, BTreeMap<String, i128>, i128);

fn triangulate_linear_equalities(
    mut eqs: Vec<(BTreeMap<String, i128>, i128)>,
    numeric_givens: &HashMap<String, Type>,
) -> Vec<LinearPivot> {
    let mut solved: Vec<LinearPivot> = Vec::new();
    while !eqs.is_empty() {
        // Prefer an equation with a unit-coefficient (|c| == 1) pivot variable,
        // breaking ties by fewest terms so constants like `qt - 1 == 0` resolve first.
        let mut best: Option<(usize, String, i128, usize)> = None;
        for (idx, (coeffs, _)) in eqs.iter().enumerate() {
            for (v, &c) in coeffs {
                if c == 0 || !numeric_givens.contains_key(v) {
                    continue;
                }
                let abs_c = c.abs();
                let nterms = coeffs.len();
                let better = match &best {
                    None => true,
                    Some((_, _, best_abs, best_terms)) => {
                        (abs_c == 1 && *best_abs != 1)
                            || (abs_c == *best_abs && nterms < *best_terms)
                            || (abs_c != 1 && *best_abs != 1 && abs_c < *best_abs)
                    }
                };
                if better {
                    best = Some((idx, v.clone(), abs_c, nterms));
                }
            }
        }
        let Some((eq_idx, pivot_var, _, _)) = best else {
            break;
        };
        let (mut coeffs, c_const) = eqs.swap_remove(eq_idx);
        let pivot_coeff = coeffs.remove(&pivot_var).unwrap_or(0);
        if pivot_coeff == 0 {
            continue;
        }
        // Substitute pivot_var out of remaining equations using exact integer arithmetic:
        // pivot_coeff * pivot_var = -(coeffs_rest + c_const)
        for (oc, oconst) in &mut eqs {
            let Some(k) = oc.remove(&pivot_var) else {
                continue;
            };
            if k == 0 {
                continue;
            }
            let Some(new_const) = oconst
                .checked_mul(pivot_coeff)
                .and_then(|lhs| k.checked_mul(c_const).and_then(|rhs| lhs.checked_sub(rhs)))
            else {
                oc.clear();
                continue;
            };
            let mut next_map = BTreeMap::new();
            let mut overflow = false;
            for (ov, &oval) in oc.iter() {
                if let Some(scaled) = oval.checked_mul(pivot_coeff) {
                    if scaled != 0 {
                        next_map.insert(ov.clone(), scaled);
                    }
                } else {
                    overflow = true;
                    break;
                }
            }
            if !overflow {
                for (rv, &rval) in &coeffs {
                    if let Some(sub) = k.checked_mul(rval) {
                        let entry = next_map.entry(rv.clone()).or_insert(0);
                        if let Some(nv) = entry.checked_sub(sub) {
                            *entry = nv;
                        } else {
                            overflow = true;
                            break;
                        }
                    } else {
                        overflow = true;
                        break;
                    }
                }
            }
            if overflow {
                oc.clear();
            } else {
                next_map.retain(|_, v| *v != 0);
                *oc = next_map;
                *oconst = new_const;
            }
        }
        eqs.retain(|(m, _)| !m.is_empty());
        solved.push((pivot_var, pivot_coeff, coeffs, c_const));
    }
    solved
}

fn apply_linear_pivots(
    env: &mut BTreeMap<String, Value>,
    pivots: &[LinearPivot],
    numeric_givens: &HashMap<String, Type>,
) -> bool {
    for (pvar, pcoeff, rest, c_const) in pivots.iter().rev() {
        let mut sum = *c_const;
        for (u, &ucoeff) in rest {
            let Some(Value::Int(uval)) = env.get(u) else {
                return false;
            };
            let Some(prod) = ucoeff.checked_mul(*uval) else {
                return false;
            };
            let Some(ns) = sum.checked_add(prod) else {
                return false;
            };
            sum = ns;
        }
        let Some(neg_sum) = sum.checked_neg() else {
            return false;
        };
        if neg_sum % *pcoeff != 0 {
            return false;
        }
        let val = neg_sum / *pcoeff;
        if matches!(numeric_givens.get(pvar), Some(Type::Nat)) && val < 0 {
            return false;
        }
        env.insert(pvar.clone(), Value::Int(val));
    }
    true
}

fn generate_probe_envs(
    givens: &[GivenBinding],
    preds: &[&Expr],
    witness_env: &BTreeMap<String, Value>,
) -> Vec<BTreeMap<String, Value>> {
    if givens.is_empty() {
        return vec![witness_env.clone()];
    }

    if let Some(finite) = infer_finite_domain(givens, preds, 2_000) {
        if !finite.is_empty() {
            return finite
                .into_iter()
                .map(|mut e| {
                    for (k, v) in witness_env {
                        e.entry(k.clone()).or_insert_with(|| v.clone());
                    }
                    e
                })
                .collect();
        }
    }

    let mut constants = Vec::new();
    for p in preds {
        collect_constants(p, &mut constants);
    }

    let mut out = Vec::new();

    if givens.len() == 1 {
        let g = &givens[0];
        let vals = match g.ty {
            Type::Bool => vec![Value::Bool(false), Value::Bool(true)],
            Type::Nat => {
                let mut xs: Vec<i128> = (0..=80).collect();
                for &c in &constants {
                    if c >= 0 {
                        xs.push(c);
                        if c > 0 {
                            xs.push(c - 1);
                        }
                        xs.push(c + 1);
                    }
                }
                xs.sort_unstable();
                xs.dedup();
                xs.into_iter().map(Value::Int).collect()
            }
            Type::Int => {
                let mut xs: Vec<i128> = (-40..=40).collect();
                for &c in &constants {
                    xs.extend([c - 1, c, c + 1]);
                }
                xs.sort_unstable();
                xs.dedup();
                xs.into_iter().map(Value::Int).collect()
            }
            Type::ListInt => sample_lists(),
        };
        for v in vals {
            let mut env = witness_env.clone();
            env.insert(g.name.clone(), v);
            out.push(env);
        }
        return out;
    }

    if givens.len() == 2 && givens.iter().all(|g| g.ty.is_numeric()) {
        let range = |ty: Type| -> Vec<i128> {
            let mut r: Vec<i128> = match ty {
                Type::Nat => (0..=25).collect(),
                _ => (-12..=12).collect(),
            };
            for &c in &constants {
                if !matches!(ty, Type::Nat) || c >= 0 {
                    r.push(c);
                }
            }
            r.sort_unstable();
            r.dedup();
            r
        };
        let r0 = range(givens[0].ty);
        let r1 = range(givens[1].ty);
        for &x in &r0 {
            for &y in &r1 {
                let mut env = witness_env.clone();
                env.insert(givens[0].name.clone(), Value::Int(x));
                env.insert(givens[1].name.clone(), Value::Int(y));
                out.push(env);
            }
        }
        return out;
    }

    // Multi-variable / mixed / ListInt probing: structured corners + deterministic SplitMix64
    let corner_patterns: &[&[i128]] = &[
        &[0, 0, 0, 0],
        &[1, 1, 1, 1],
        &[1, 0, 0, 0],
        &[2, 1, 0, 0],
        &[3, 1, 0, 0],
        &[3, 2, 1, 0],
        &[4, 2, 1, 0],
        &[1, 2, 3, 4],
        &[-1, 0, 1, 2],
        &[-3, 2, -1, 0],
        &[2, -1, 3, -2],
    ];

    for pat in corner_patterns {
        let mut env = witness_env.clone();
        for (idx, g) in givens.iter().enumerate() {
            let v = pat[idx % pat.len()];
            let val = match g.ty {
                Type::Nat => Value::Int(v.abs()),
                Type::Int => Value::Int(v),
                Type::Bool => Value::Bool(v % 2 != 0),
                Type::ListInt => sample_lists()[idx % 6].clone(),
            };
            env.insert(g.name.clone(), val);
        }
        out.push(env);
    }

    let lists = sample_lists();
    let mut rng = SplitMix64::new(0x5EED_EFAC_2026_1129);
    for step in 0..2_500usize {
        let mut env = witness_env.clone();
        for (idx, g) in givens.iter().enumerate() {
            let val = match g.ty {
                Type::Nat => {
                    let (lo_opt, hi_opt) = infer_var_bounds(&g.name, g.ty, preds);
                    let lo = lo_opt.unwrap_or(0).max(0);
                    let hi = hi_opt.unwrap_or(lo + 16).max(lo);
                    Value::Int(rng.gen_range(lo, hi))
                }
                Type::Int => {
                    let (lo_opt, hi_opt) = infer_var_bounds(&g.name, g.ty, preds);
                    let lo = lo_opt.unwrap_or(-12);
                    let hi = hi_opt.unwrap_or(lo.max(-12) + 24).max(lo);
                    Value::Int(rng.gen_range(lo, hi))
                }
                Type::Bool => Value::Bool((rng.next_u64() & 1) == 1),
                Type::ListInt => {
                    if step < lists.len() && idx == 0 {
                        lists[step].clone()
                    } else {
                        let n = rng.gen_range(1, 7) as usize;
                        let mut cur = rng.gen_range(1, 4);
                        let mut v = Vec::with_capacity(n);
                        for _ in 0..n {
                            v.push(cur);
                            cur += rng.gen_range(1, 7);
                        }
                        Value::ListInt(v)
                    }
                }
            };
            env.insert(g.name.clone(), val);
        }
        out.push(env);
    }

    // Also project probe states onto any conjunctive linear equality manifold
    // (e.g. vanishing loci like `pt - qt == 0 and 3 * pv - qv == 0 and qt - 1 == 0`)
    // so valid low-dimensional equality subspaces are reliably sampled for both
    // non-vacuity (EFM0401) and falsification.
    let numeric_givens: HashMap<String, Type> = givens
        .iter()
        .filter(|g| g.ty.is_numeric())
        .map(|g| (g.name.clone(), g.ty))
        .collect();
    let lin_eqs = collect_linear_equalities(preds, witness_env);
    if !lin_eqs.is_empty() {
        let pivots = triangulate_linear_equalities(lin_eqs, &numeric_givens);
        if !pivots.is_empty() {
            let mut proj_rng = SplitMix64::new(0xE0A1_1700_2026_1214);
            for step in 0..800usize {
                let mut env = witness_env.clone();
                for g in givens {
                    let val = match g.ty {
                        Type::Nat => {
                            let (lo_opt, hi_opt) = infer_var_bounds(&g.name, g.ty, preds);
                            let lo = lo_opt.unwrap_or(0).max(0);
                            let hi = hi_opt.unwrap_or(lo + 12).max(lo);
                            if step < 20 {
                                Value::Int(lo + (step as i128 % ((hi - lo).max(0) + 1)))
                            } else {
                                Value::Int(proj_rng.gen_range(lo, hi))
                            }
                        }
                        Type::Int => {
                            let (lo_opt, hi_opt) = infer_var_bounds(&g.name, g.ty, preds);
                            let lo = lo_opt.unwrap_or(-8);
                            let hi = hi_opt.unwrap_or(lo.max(-8) + 16).max(lo);
                            Value::Int(proj_rng.gen_range(lo, hi))
                        }
                        Type::Bool => Value::Bool((proj_rng.next_u64() & 1) == 1),
                        Type::ListInt => sample_lists()[step % 12].clone(),
                    };
                    env.insert(g.name.clone(), val);
                }
                if apply_linear_pivots(&mut env, &pivots, &numeric_givens) {
                    out.push(env);
                }
            }
        }
    }

    out
}

fn sample_lists() -> Vec<Value> {
    vec![
        Value::ListInt(vec![]),
        Value::ListInt(vec![1]),
        Value::ListInt(vec![1, 2]),
        Value::ListInt(vec![1, 2, 5]),
        Value::ListInt(vec![1, 2, 5, 10, 12]),
        Value::ListInt(vec![1, 2, 5, 11, 19, 24, 26]),
        Value::ListInt(vec![1, 2, 3, 4]),
        Value::ListInt(vec![1, 2, 5, 10, 11]),
        Value::ListInt(vec![1, 3, 7, 15]),
        Value::ListInt(vec![2, 5, 11, 23]),
        Value::ListInt(vec![1, 4, 13, 28]),
        Value::ListInt(vec![3, 1, 2]),
    ]
}

fn describe_failure(
    goal: &Expr,
    env: &BTreeMap<String, Value>,
    defs: &HashMap<String, &DefDecl>,
) -> Option<String> {
    if let ExprKind::Binary { op, left, right } = &goal.kind {
        if op.is_comparison() {
            if let (Ok(lv), Ok(rv)) = (
                eval_expr(left, env, defs, 0),
                eval_expr(right, env, defs, 0),
            ) {
                return Some(format!("LHS = {}, RHS = {}", lv.display(), rv.display()));
            }
        }
    }
    if let ExprKind::Call { name, args, .. } = &goal.kind {
        if name == "is_sidon" && args.len() == 1 {
            if let Ok(Value::ListInt(xs)) = eval_expr(&args[0], env, defs, 0) {
                if let Some(msg) = find_sidon_collision(&xs) {
                    return Some(msg);
                }
            }
        } else if name == "is_sum_free" && args.len() == 1 {
            if let Ok(Value::ListInt(xs)) = eval_expr(&args[0], env, defs, 0) {
                if let Some(msg) = find_sum_free_collision(&xs) {
                    return Some(msg);
                }
            }
        } else if name == "all_le_list" && args.len() == 2 {
            if let (Ok(Value::ListInt(xs)), Ok(Value::ListInt(ys))) = (
                eval_expr(&args[0], env, defs, 0),
                eval_expr(&args[1], env, defs, 0),
            ) {
                if xs.len() != ys.len() {
                    return Some(format!(
                        "all_le_list length mismatch: {} vs {}",
                        xs.len(),
                        ys.len()
                    ));
                }
                for (i, (&x, &y)) in xs.iter().zip(ys.iter()).enumerate() {
                    if x > y {
                        return Some(format!("all_le_list failed at index {}: {} > {}", i, x, y));
                    }
                }
            }
        }
    }
    None
}

pub fn probe_obligation(
    givens: &[GivenBinding],
    preds: &[&Expr],
    goal: &Expr,
    witness_env: &BTreeMap<String, Value>,
    defs: &HashMap<String, &DefDecl>,
) -> ProbeOutcome {
    let envs = generate_probe_envs(givens, preds, witness_env);
    let mut tested = 0usize;
    let mut assumption_hits = 0usize;

    for env in envs {
        tested += 1;
        let mut ok_assumptions = true;
        for &p in preds {
            match eval_expr(p, &env, defs, 0) {
                Ok(Value::Bool(true)) => {}
                _ => {
                    ok_assumptions = false;
                    break;
                }
            }
        }
        if !ok_assumptions {
            continue;
        }
        assumption_hits += 1;

        match eval_expr(goal, &env, defs, 0) {
            Ok(Value::Bool(true)) => {}
            Ok(Value::Bool(false)) => {
                let assignment = givens
                    .iter()
                    .filter_map(|g| env.get(&g.name).map(|v| (g.name.clone(), v.display())))
                    .collect();
                let detail = describe_failure(goal, &env, defs);
                return ProbeOutcome {
                    tested,
                    assumption_hits,
                    counterexample: Some(Counterexample { assignment, detail }),
                };
            }
            Err(EvalError::Overflow) | Err(EvalError::Runtime(_)) => continue,
            Ok(other) => {
                let assignment = givens
                    .iter()
                    .filter_map(|g| env.get(&g.name).map(|v| (g.name.clone(), v.display())))
                    .collect();
                return ProbeOutcome {
                    tested,
                    assumption_hits,
                    counterexample: Some(Counterexample {
                        assignment,
                        detail: Some(format!("goal evaluated to non-bool {}", other.display())),
                    }),
                };
            }
        }
    }

    ProbeOutcome {
        tested,
        assumption_hits,
        counterexample: None,
    }
}
