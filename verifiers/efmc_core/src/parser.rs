use crate::ast::*;
use crate::lexer::{Token, TokenKind};
use crate::span::{Diagnostic, Span};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        self.tokens
            .get(self.pos)
            .unwrap_or_else(|| self.tokens.last().expect("EOF token must exist"))
    }

    fn peek_next(&self) -> Option<&Token> {
        self.tokens.get(self.pos + 1)
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if !matches!(tok.kind, TokenKind::Eof) {
            self.pos += 1;
        }
        tok
    }

    fn is_eof(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Eof)
    }

    fn expect_ident(&mut self, what: &str) -> Result<(String, Span), Diagnostic> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::Ident(s) => {
                self.advance();
                Ok((s, tok.span))
            }
            _ => Err(Diagnostic::error(
                "EFM0002",
                format!("expected {} identifier, found {:?}", what, tok.kind),
                tok.span,
                format!("expected {}", what),
            )),
        }
    }

    fn expect_kind(&mut self, expected: TokenKind, label: &str) -> Result<Span, Diagnostic> {
        let tok = self.peek().clone();
        if tok.kind == expected {
            self.advance();
            Ok(tok.span)
        } else {
            Err(Diagnostic::error(
                "EFM0002",
                format!("expected `{}`, found {:?}", label, tok.kind),
                tok.span,
                format!("expected `{}`", label),
            ))
        }
    }

    fn parse_type(&mut self) -> Result<Type, Diagnostic> {
        let (name, span) = self.expect_ident("type (`Nat`, `Int`, `Bool`, `ListInt`)")?;
        match name.as_str() {
            "Nat" => Ok(Type::Nat),
            "Int" => Ok(Type::Int),
            "Bool" => Ok(Type::Bool),
            "ListInt" => Ok(Type::ListInt),
            _ => Err(Diagnostic::error(
                "EFM0002",
                format!("unknown type `{}`", name),
                span,
                "expected one of `Nat`, `Int`, `Bool`, `ListInt`",
            )),
        }
    }

    pub fn parse_module(&mut self) -> Result<Module, Diagnostic> {
        let name = if matches!(self.peek().kind, TokenKind::Module) {
            self.advance();
            let (mod_name, _) = self.expect_ident("module name")?;
            if matches!(self.peek().kind, TokenKind::Semi) {
                self.advance();
            }
            mod_name
        } else {
            "Main".to_string()
        };

        let mut items = Vec::new();
        while !self.is_eof() {
            match &self.peek().kind {
                TokenKind::Def => items.push(Item::Def(self.parse_def()?)),
                TokenKind::Witness => items.push(Item::Witness(self.parse_witness()?)),
                TokenKind::Theorem => items.push(Item::Theorem(self.parse_theorem(false)?)),
                TokenKind::Conjecture => items.push(Item::Theorem(self.parse_theorem(true)?)),
                _ => {
                    let tok = self.peek().clone();
                    return Err(Diagnostic::error(
                        "EFM0002",
                        format!(
                            "unexpected token `{:?}` at top level; expected `def`, `witness`, `theorem`, or `conjecture`",
                            tok.kind
                        ),
                        tok.span,
                        "unexpected top-level token",
                    ));
                }
            }
        }

        Ok(Module { name, items })
    }

    fn parse_def(&mut self) -> Result<DefDecl, Diagnostic> {
        let start_span = self.expect_kind(TokenKind::Def, "def")?;
        let (name, name_span) = self.expect_ident("function name")?;
        self.expect_kind(TokenKind::LParen, "(")?;
        let mut params = Vec::new();
        if !matches!(self.peek().kind, TokenKind::RParen) {
            loop {
                let (pname, pspan) = self.expect_ident("parameter name")?;
                self.expect_kind(TokenKind::Colon, ":")?;
                let pty = self.parse_type()?;
                params.push((pname, pty, pspan));
                if matches!(self.peek().kind, TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.expect_kind(TokenKind::RParen, ")")?;
        self.expect_kind(TokenKind::Arrow, "->")?;
        let ret_ty = self.parse_type()?;
        self.expect_kind(TokenKind::Assign, ":=")?;
        let body = self.parse_expr()?;
        let end_span = body.span;
        Ok(DefDecl {
            name,
            name_span,
            params,
            ret_ty,
            body,
            span: Span::merge(start_span, end_span),
        })
    }

    fn parse_witness(&mut self) -> Result<WitnessDecl, Diagnostic> {
        let start_span = self.expect_kind(TokenKind::Witness, "witness")?;
        let (name, name_span) = self.expect_ident("witness name")?;
        self.expect_kind(TokenKind::Colon, ":")?;
        let ty = self.parse_type()?;
        self.expect_kind(TokenKind::Assign, ":=")?;
        let value = self.parse_expr()?;
        let end_span = value.span;
        Ok(WitnessDecl {
            name,
            name_span,
            ty,
            value,
            span: Span::merge(start_span, end_span),
        })
    }

    fn parse_given_clause(&mut self, out: &mut Vec<GivenBinding>) -> Result<(), Diagnostic> {
        self.expect_kind(TokenKind::Given, "given")?;
        loop {
            let (name, span) = self.expect_ident("variable name")?;
            self.expect_kind(TokenKind::Colon, ":")?;
            let ty = self.parse_type()?;
            let guard = if matches!(self.peek().kind, TokenKind::Where) {
                self.advance();
                Some(self.parse_expr()?)
            } else {
                None
            };
            out.push(GivenBinding {
                name,
                ty,
                guard,
                span,
            });
            if matches!(self.peek().kind, TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        Ok(())
    }

    fn parse_context_clauses(
        &mut self,
        givens: &mut Vec<GivenBinding>,
        extra_guards: &mut Vec<Expr>,
        assumes: &mut Vec<AssumeDecl>,
    ) -> Result<(), Diagnostic> {
        let mut auto_idx = 1usize;
        loop {
            match self.peek().kind {
                TokenKind::Given => self.parse_given_clause(givens)?,
                TokenKind::When | TokenKind::Where => {
                    self.advance();
                    extra_guards.push(self.parse_expr()?);
                }
                TokenKind::Assume => {
                    let start = self.advance().span;
                    let is_labeled = matches!(self.peek().kind, TokenKind::Ident(_))
                        && matches!(self.peek_next().map(|t| &t.kind), Some(TokenKind::Colon));
                    let label = if is_labeled {
                        let (lbl, _) = self.expect_ident("assumption label")?;
                        self.expect_kind(TokenKind::Colon, ":")?;
                        lbl
                    } else {
                        let lbl = format!("h_{}", auto_idx);
                        auto_idx += 1;
                        lbl
                    };
                    let expr = self.parse_expr()?;
                    let end = expr.span;
                    assumes.push(AssumeDecl {
                        label,
                        expr,
                        span: Span::merge(start, end),
                    });
                }
                _ => break,
            }
            while matches!(self.peek().kind, TokenKind::Semi) {
                self.advance();
            }
        }
        Ok(())
    }

    fn parse_theorem(&mut self, is_conjecture: bool) -> Result<TheoremDecl, Diagnostic> {
        if is_conjecture {
            self.expect_kind(TokenKind::Conjecture, "conjecture")?;
        } else {
            self.expect_kind(TokenKind::Theorem, "theorem")?;
        }
        let (name, name_span) = self.expect_ident("theorem name")?;
        if matches!(self.peek().kind, TokenKind::Colon) {
            self.advance();
        }

        let mut givens = Vec::new();
        let mut extra_guards = Vec::new();
        let mut assumes = Vec::new();
        self.parse_context_clauses(&mut givens, &mut extra_guards, &mut assumes)?;

        self.expect_kind(TokenKind::Show, "show")?;
        let goal = self.parse_expr()?;
        let goal_span = goal.span;

        let mut claims = Vec::new();
        let (conclude, conclude_span) = if matches!(self.peek().kind, TokenKind::By) {
            let by_span = self.advance().span;
            let (just, end_span) = self.parse_justification(by_span)?;
            (just, end_span)
        } else {
            self.expect_kind(TokenKind::Proof, "proof")?;
            while matches!(self.peek().kind, TokenKind::Claim) {
                claims.push(self.parse_claim()?);
            }
            let c_span = self.expect_kind(TokenKind::Conclude, "conclude")?;
            self.expect_kind(TokenKind::By, "by")?;
            let (just, j_span) = self.parse_justification(c_span)?;
            self.expect_kind(TokenKind::End, "end")?;
            (just, j_span)
        };

        Ok(TheoremDecl {
            is_conjecture,
            name,
            name_span,
            givens,
            extra_guards,
            assumes,
            goal,
            goal_span,
            claims,
            conclude,
            conclude_span,
        })
    }

    fn parse_claim(&mut self) -> Result<ClaimDecl, Diagnostic> {
        self.expect_kind(TokenKind::Claim, "claim")?;
        let (name, name_span) = self.expect_ident("claim name")?;
        if matches!(self.peek().kind, TokenKind::Colon) {
            self.advance();
        }
        let mut givens = Vec::new();
        let mut extra_guards = Vec::new();
        let mut assumes = Vec::new();
        self.parse_context_clauses(&mut givens, &mut extra_guards, &mut assumes)?;

        self.expect_kind(TokenKind::Show, "show")?;
        let goal = self.parse_expr()?;
        let goal_span = goal.span;

        // Allow trailing context clauses (`when` / `assume` / `given`) after `show <goal>`
        self.parse_context_clauses(&mut givens, &mut extra_guards, &mut assumes)?;

        let (justification, just_span) = if matches!(self.peek().kind, TokenKind::Proof) {
            self.advance();
            if matches!(self.peek().kind, TokenKind::Conclude) {
                self.advance();
            }
            let by_span = self.expect_kind(TokenKind::By, "by")?;
            let (just, jspan) = self.parse_justification(by_span)?;
            self.expect_kind(TokenKind::End, "end")?;
            (just, jspan)
        } else {
            let by_span = self.expect_kind(TokenKind::By, "by")?;
            self.parse_justification(by_span)?
        };

        Ok(ClaimDecl {
            name,
            name_span,
            givens,
            extra_guards,
            assumes,
            goal,
            goal_span,
            justification,
            just_span,
        })
    }

    fn parse_ident_list(&mut self) -> Result<(Vec<(String, Span)>, Span), Diagnostic> {
        self.expect_kind(TokenKind::LParen, "(")?;
        let mut items = Vec::new();
        if !matches!(self.peek().kind, TokenKind::RParen) {
            loop {
                items.push(self.expect_ident("claim name")?);
                if matches!(self.peek().kind, TokenKind::Comma) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        let end = self.expect_kind(TokenKind::RParen, ")")?;
        Ok((items, end))
    }

    fn parse_justification(&mut self, start_span: Span) -> Result<(Justification, Span), Diagnostic> {
        let (tactic, tactic_span) = if matches!(self.peek().kind, TokenKind::Witness) {
            let sp = self.advance().span;
            ("witness".to_string(), sp)
        } else {
            self.expect_ident("justification tactic")?
        };
        match tactic.as_str() {
            "unproven" => Ok((Justification::Unproven, Span::merge(start_span, tactic_span))),
            "eval" | "decide" => Ok((Justification::Eval, Span::merge(start_span, tactic_span))),
            "linear" => Ok((Justification::Linear, Span::merge(start_span, tactic_span))),
            "ring" | "algebra" => Ok((Justification::Ring, Span::merge(start_span, tactic_span))),
            "sos" => {
                self.expect_kind(TokenKind::LParen, "(")?;
                let expr = self.parse_expr()?;
                let end = self.expect_kind(TokenKind::RParen, ")")?;
                Ok((Justification::Sos(expr), Span::merge(start_span, end)))
            }
            "pos_mul" | "cancel_mul" => {
                self.expect_kind(TokenKind::LParen, "(")?;
                let multiplier = self.parse_expr()?;
                self.expect_kind(TokenKind::Comma, ",")?;
                let (mult_claim, mult_span) = self.expect_ident("multiplier inequality claim")?;
                let zero_claim = if matches!(self.peek().kind, TokenKind::Comma) {
                    self.advance();
                    Some(self.expect_ident("multiplier zero-locus claim")?)
                } else {
                    None
                };
                let end = self.expect_kind(TokenKind::RParen, ")")?;
                Ok((
                    Justification::PosMul {
                        multiplier,
                        mult_claim,
                        mult_span,
                        zero_claim,
                    },
                    Span::merge(start_span, end),
                ))
            }
            "witness" => {
                if matches!(self.peek().kind, TokenKind::LParen) {
                    let (items, end) = self.parse_ident_list()?;
                    if items.is_empty() {
                        return Err(Diagnostic::error(
                            "EFM0002",
                            "expected at least one witness name inside `by witness(...)`",
                            Span::merge(start_span, end),
                            "pass one or more declared witness names, e.g. `by witness(w1, w2)`",
                        ));
                    }
                    Ok((
                        Justification::Witness(items),
                        Span::merge(start_span, end),
                    ))
                } else {
                    let (wname, wspan) = self.expect_ident("witness name")?;
                    Ok((
                        Justification::Witness(vec![(wname, wspan)]),
                        Span::merge(start_span, wspan),
                    ))
                }
            }
            "cases" => {
                let (items, end) = self.parse_ident_list()?;
                Ok((Justification::Cases(items), Span::merge(start_span, end)))
            }
            "wlog_order" | "symm_order" => {
                let (mut items, end) = self.parse_ident_list()?;
                if items.len() < 3 {
                    return Err(Diagnostic::error(
                        "EFM0002",
                        "expected `wlog_order(v_1, ..., v_k, ordered_claim)` with at least two variables and one claim name",
                        Span::merge(start_span, end),
                        "pass at least two ordered variables followed by the ordered claim name, e.g. `by wlog_order(a, b, ord_claim)`",
                    ));
                }
                let (ordered_claim, claim_span) = items.pop().unwrap();
                Ok((
                    Justification::WlogOrder {
                        vars: items,
                        ordered_claim,
                        claim_span,
                    },
                    Span::merge(start_span, end),
                ))
            }
            "from" => {
                let (items, end) = self.parse_ident_list()?;
                Ok((Justification::From(items), Span::merge(start_span, end)))
            }
            "induction" => {
                self.expect_kind(TokenKind::LParen, "(")?;
                let (var, var_span) = self.expect_ident("induction variable")?;
                self.expect_kind(TokenKind::Comma, ",")?;
                let (base, base_span) = self.expect_ident("base claim")?;
                self.expect_kind(TokenKind::Comma, ",")?;
                let (step, step_span) = self.expect_ident("step claim")?;
                let end = self.expect_kind(TokenKind::RParen, ")")?;
                Ok((
                    Justification::Induction {
                        var,
                        var_span,
                        base,
                        base_span,
                        step,
                        step_span,
                    },
                    Span::merge(start_span, end),
                ))
            }
            other if !matches!(self.peek().kind, TokenKind::LParen)
                && !matches!(other, "sorry" | "admit" | "axiom") =>
            {
                Ok((
                    Justification::From(vec![(tactic, tactic_span)]),
                    Span::merge(start_span, tactic_span),
                ))
            }
            _ => Err(Diagnostic::error(
                "EFM0002",
                format!("unknown justification `{}`", tactic),
                tactic_span,
                "expected `eval`, `linear`, `ring`, `sos(...)`, `pos_mul(...)`, `witness(...)`, `cases(...)`, `wlog_order(...)`, `induction(...)`, `from(...)`, or `unproven`",
            )),
        }
    }

    pub fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        if matches!(self.peek().kind, TokenKind::If) {
            let start = self.advance().span;
            let cond = self.parse_expr()?;
            self.expect_kind(TokenKind::Then, "then")?;
            let then_branch = self.parse_expr()?;
            self.expect_kind(TokenKind::Else, "else")?;
            let else_branch = self.parse_expr()?;
            let end = else_branch.span;
            return Ok(Expr {
                kind: ExprKind::If {
                    cond: Box::new(cond),
                    then_branch: Box::new(then_branch),
                    else_branch: Box::new(else_branch),
                },
                span: Span::merge(start, end),
            });
        }
        self.parse_implies()
    }

    fn parse_implies(&mut self) -> Result<Expr, Diagnostic> {
        let left = self.parse_or()?;
        if matches!(self.peek().kind, TokenKind::Implies) {
            self.advance();
            let right = self.parse_implies()?;
            let span = Span::merge(left.span, right.span);
            Ok(Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Implies,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            })
        } else {
            Ok(left)
        }
    }

    fn parse_or(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_and()?;
        while matches!(self.peek().kind, TokenKind::Or) {
            self.advance();
            let right = self.parse_and()?;
            let span = Span::merge(expr.span, right.span);
            expr = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Or,
                    left: Box::new(expr),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(expr)
    }

    fn parse_and(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_cmp()?;
        while matches!(self.peek().kind, TokenKind::And) {
            self.advance();
            let right = self.parse_cmp()?;
            let span = Span::merge(expr.span, right.span);
            expr = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::And,
                    left: Box::new(expr),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(expr)
    }

    fn parse_cmp(&mut self) -> Result<Expr, Diagnostic> {
        let mut prev = self.parse_add()?;
        let mut acc: Option<Expr> = None;
        loop {
            let op = match self.peek().kind {
                TokenKind::Eq => BinaryOp::Eq,
                TokenKind::Ne => BinaryOp::Ne,
                TokenKind::Lt => BinaryOp::Lt,
                TokenKind::Le => BinaryOp::Le,
                TokenKind::Gt => BinaryOp::Gt,
                TokenKind::Ge => BinaryOp::Ge,
                _ => break,
            };
            self.advance();
            let right = self.parse_add()?;
            let cmp_span = Span::merge(prev.span, right.span);
            let cmp = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(prev),
                    right: Box::new(right.clone()),
                },
                span: cmp_span,
            };
            acc = Some(match acc {
                None => cmp,
                Some(lhs) => {
                    let span = Span::merge(lhs.span, cmp.span);
                    Expr {
                        kind: ExprKind::Binary {
                            op: BinaryOp::And,
                            left: Box::new(lhs),
                            right: Box::new(cmp),
                        },
                        span,
                    }
                }
            });
            prev = right;
        }
        Ok(acc.unwrap_or(prev))
    }

    fn parse_add(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_mul()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinaryOp::Add,
                TokenKind::Minus => BinaryOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_mul()?;
            let span = Span::merge(expr.span, right.span);
            expr = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(expr),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(expr)
    }

    fn parse_mul(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_unary()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinaryOp::Mul,
                TokenKind::Slash => BinaryOp::Div,
                TokenKind::Percent => BinaryOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            let span = Span::merge(expr.span, right.span);
            expr = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(expr),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expr, Diagnostic> {
        match self.peek().kind {
            TokenKind::Minus => {
                let start = self.advance().span;
                let inner = self.parse_unary()?;
                let end = inner.span;
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::Neg,
                        expr: Box::new(inner),
                    },
                    span: Span::merge(start, end),
                })
            }
            TokenKind::Not => {
                let start = self.advance().span;
                let inner = self.parse_unary()?;
                let end = inner.span;
                Ok(Expr {
                    kind: ExprKind::Unary {
                        op: UnaryOp::Not,
                        expr: Box::new(inner),
                    },
                    span: Span::merge(start, end),
                })
            }
            _ => self.parse_pow(),
        }
    }

    fn parse_pow(&mut self) -> Result<Expr, Diagnostic> {
        let base = self.parse_primary()?;
        if matches!(self.peek().kind, TokenKind::Caret) {
            self.advance();
            let exp = self.parse_unary()?;
            let span = Span::merge(base.span, exp.span);
            Ok(Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Pow,
                    left: Box::new(base),
                    right: Box::new(exp),
                },
                span,
            })
        } else {
            Ok(base)
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, Diagnostic> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::IntLit(v) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::IntLit(v),
                    span: tok.span,
                })
            }
            TokenKind::True => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::BoolLit(true),
                    span: tok.span,
                })
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::BoolLit(false),
                    span: tok.span,
                })
            }
            TokenKind::Ident(name) => {
                self.advance();
                if matches!(self.peek().kind, TokenKind::LParen) {
                    self.advance();
                    let mut args = Vec::new();
                    if !matches!(self.peek().kind, TokenKind::RParen) {
                        loop {
                            args.push(self.parse_expr()?);
                            if matches!(self.peek().kind, TokenKind::Comma) {
                                self.advance();
                            } else {
                                break;
                            }
                        }
                    }
                    let end = self.expect_kind(TokenKind::RParen, ")")?;
                    Ok(Expr {
                        kind: ExprKind::Call {
                            name,
                            name_span: tok.span,
                            args,
                        },
                        span: Span::merge(tok.span, end),
                    })
                } else {
                    Ok(Expr {
                        kind: ExprKind::Var(name),
                        span: tok.span,
                    })
                }
            }
            TokenKind::LParen => {
                self.advance();
                let inner = self.parse_expr()?;
                self.expect_kind(TokenKind::RParen, ")")?;
                Ok(inner)
            }
            TokenKind::LBracket => {
                let start = self.advance().span;
                let mut items = Vec::new();
                if !matches!(self.peek().kind, TokenKind::RBracket) {
                    loop {
                        items.push(self.parse_expr()?);
                        if matches!(self.peek().kind, TokenKind::Comma) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                }
                let end = self.expect_kind(TokenKind::RBracket, "]")?;
                Ok(Expr {
                    kind: ExprKind::ListLit(items),
                    span: Span::merge(start, end),
                })
            }
            TokenKind::If => self.parse_expr(),
            _ => Err(Diagnostic::error(
                "EFM0002",
                format!("unexpected token `{:?}` in expression", tok.kind),
                tok.span,
                "expected expression",
            )),
        }
    }
}
