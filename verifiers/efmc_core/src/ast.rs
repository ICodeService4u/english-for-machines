use crate::span::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    Nat,
    Int,
    Bool,
    ListInt,
}

impl Type {
    pub fn as_str(self) -> &'static str {
        match self {
            Type::Nat => "Nat",
            Type::Int => "Int",
            Type::Bool => "Bool",
            Type::ListInt => "ListInt",
        }
    }

    pub fn is_numeric(self) -> bool {
        matches!(self, Type::Nat | Type::Int)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: String,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Def(DefDecl),
    Witness(WitnessDecl),
    Theorem(TheoremDecl),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefDecl {
    pub name: String,
    pub name_span: Span,
    pub params: Vec<(String, Type, Span)>,
    pub ret_ty: Type,
    pub body: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WitnessDecl {
    pub name: String,
    pub name_span: Span,
    pub ty: Type,
    pub value: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GivenBinding {
    pub name: String,
    pub ty: Type,
    pub guard: Option<Expr>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssumeDecl {
    pub label: String,
    pub expr: Expr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimDecl {
    pub name: String,
    pub name_span: Span,
    pub givens: Vec<GivenBinding>,
    pub extra_guards: Vec<Expr>,
    pub assumes: Vec<AssumeDecl>,
    pub goal: Expr,
    pub goal_span: Span,
    pub justification: Justification,
    pub just_span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TheoremDecl {
    pub is_conjecture: bool,
    pub name: String,
    pub name_span: Span,
    pub givens: Vec<GivenBinding>,
    pub extra_guards: Vec<Expr>,
    pub assumes: Vec<AssumeDecl>,
    pub goal: Expr,
    pub goal_span: Span,
    pub claims: Vec<ClaimDecl>,
    pub conclude: Justification,
    pub conclude_span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Justification {
    Unproven,
    Eval,
    Linear,
    Ring,
    Sos(Expr),
    PosMul {
        multiplier: Expr,
        mult_claim: String,
        mult_span: Span,
        zero_claim: Option<(String, Span)>,
    },
    Witness(Vec<(String, Span)>),
    Cases(Vec<(String, Span)>),
    WlogOrder {
        vars: Vec<(String, Span)>,
        ordered_claim: String,
        claim_span: Span,
    },
    Induction {
        var: String,
        var_span: Span,
        base: String,
        base_span: Span,
        step: String,
        step_span: Span,
    },
    From(Vec<(String, Span)>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Implies,
}

impl BinaryOp {
    pub fn symbol(self) -> &'static str {
        match self {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Mod => "%",
            BinaryOp::Pow => "^",
            BinaryOp::Eq => "==",
            BinaryOp::Ne => "!=",
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::And => "and",
            BinaryOp::Or => "or",
            BinaryOp::Implies => "implies",
        }
    }

    pub fn is_comparison(self) -> bool {
        matches!(
            self,
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExprKind {
    IntLit(i128),
    BoolLit(bool),
    Var(String),
    ListLit(Vec<Expr>),
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Call {
        name: String,
        name_span: Span,
        args: Vec<Expr>,
    },
    If {
        cond: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Box<Expr>,
    },
}

impl Expr {
    pub fn canonical_text(&self) -> String {
        match &self.kind {
            ExprKind::IntLit(v) => v.to_string(),
            ExprKind::BoolLit(b) => b.to_string(),
            ExprKind::Var(name) => name.clone(),
            ExprKind::ListLit(items) => {
                let parts: Vec<String> = items.iter().map(|e| e.canonical_text()).collect();
                format!("[{}]", parts.join(", "))
            }
            ExprKind::Unary { op, expr } => match op {
                UnaryOp::Neg => format!("-({})", expr.canonical_text()),
                UnaryOp::Not => format!("not ({})", expr.canonical_text()),
            },
            ExprKind::Binary { op, left, right } => {
                format!(
                    "({} {} {})",
                    left.canonical_text(),
                    op.symbol(),
                    right.canonical_text()
                )
            }
            ExprKind::Call { name, args, .. } => {
                let parts: Vec<String> = args.iter().map(|a| a.canonical_text()).collect();
                format!("{}({})", name, parts.join(", "))
            }
            ExprKind::If {
                cond,
                then_branch,
                else_branch,
            } => {
                format!(
                    "(if {} then {} else {})",
                    cond.canonical_text(),
                    then_branch.canonical_text(),
                    else_branch.canonical_text()
                )
            }
        }
    }
}
