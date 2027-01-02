use crate::span::{Diagnostic, Span};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    // Structural keywords
    Module,
    Def,
    Witness,
    Theorem,
    Conjecture,
    Given,
    Where,
    When,
    Assume,
    Show,
    Proof,
    Claim,
    By,
    Conclude,
    End,
    If,
    Then,
    Else,
    And,
    Or,
    Not,
    Implies,
    True,
    False,

    // Identifiers and literals
    Ident(String),
    IntLit(i128),

    // Operators and punctuation
    Assign,   // :=
    Eq,       // ==
    Ne,       // !=
    Le,       // <=
    Ge,       // >=
    Arrow,    // ->
    Lt,       // <
    Gt,       // >
    Plus,     // +
    Minus,    // -
    Star,     // *
    Slash,    // /
    Percent,  // %
    Caret,    // ^
    Colon,    // :
    Comma,    // ,
    Semi,     // ;
    LParen,   // (
    RParen,   // )
    LBracket, // [
    RBracket, // ]

    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

pub fn tokenize(source: &str) -> Result<Vec<Token>, Diagnostic> {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut line = 1usize;
    let mut col = 1usize;
    let mut tokens = Vec::new();

    while i < len {
        let b = bytes[i];

        // Whitespace
        if b == b' ' || b == b'\t' || b == b'\r' {
            i += 1;
            col += 1;
            continue;
        }
        if b == b'\n' {
            i += 1;
            line += 1;
            col = 1;
            continue;
        }

        // Line comments (# or --)
        if b == b'#' || (b == b'-' && i + 1 < len && bytes[i + 1] == b'-') {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        let start = i;
        let start_col = col;

        // Multi-char operators
        if i + 1 < len {
            let two = &bytes[i..i + 2];
            let kind = match two {
                b":=" => Some(TokenKind::Assign),
                b"==" => Some(TokenKind::Eq),
                b"!=" => Some(TokenKind::Ne),
                b"<=" => Some(TokenKind::Le),
                b">=" => Some(TokenKind::Ge),
                b"->" => Some(TokenKind::Arrow),
                b"**" => Some(TokenKind::Caret),
                _ => None,
            };
            if let Some(k) = kind {
                i += 2;
                col += 2;
                tokens.push(Token {
                    kind: k,
                    span: Span::new(start, i, line, start_col),
                });
                continue;
            }
        }

        // Single-char punctuation/operators
        let single = match b {
            b'<' => Some(TokenKind::Lt),
            b'>' => Some(TokenKind::Gt),
            b'+' => Some(TokenKind::Plus),
            b'-' => Some(TokenKind::Minus),
            b'*' => Some(TokenKind::Star),
            b'/' => Some(TokenKind::Slash),
            b'%' => Some(TokenKind::Percent),
            b'^' => Some(TokenKind::Caret),
            b':' => Some(TokenKind::Colon),
            b',' => Some(TokenKind::Comma),
            b';' => Some(TokenKind::Semi),
            b'(' => Some(TokenKind::LParen),
            b')' => Some(TokenKind::RParen),
            b'[' => Some(TokenKind::LBracket),
            b']' => Some(TokenKind::RBracket),
            _ => None,
        };
        if let Some(k) = single {
            i += 1;
            col += 1;
            tokens.push(Token {
                kind: k,
                span: Span::new(start, i, line, start_col),
            });
            continue;
        }

        // Integer literal
        if b.is_ascii_digit() {
            while i < len && (bytes[i].is_ascii_digit() || bytes[i] == b'_') {
                i += 1;
                col += 1;
            }
            let raw = &source[start..i];
            let clean: String = raw.chars().filter(|c| *c != '_').collect();
            let val = clean.parse::<i128>().map_err(|_| {
                Diagnostic::error(
                    "EFM0001",
                    format!("integer literal `{}` overflows 128-bit range", raw),
                    Span::new(start, i, line, start_col),
                    "literal out of range",
                )
            })?;
            tokens.push(Token {
                kind: TokenKind::IntLit(val),
                span: Span::new(start, i, line, start_col),
            });
            continue;
        }

        // Identifiers & keywords
        if b.is_ascii_alphabetic() || b == b'_' {
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
                col += 1;
            }
            let word = &source[start..i];
            let kind = match word {
                "module" => TokenKind::Module,
                "def" => TokenKind::Def,
                "witness" => TokenKind::Witness,
                "theorem" => TokenKind::Theorem,
                "conjecture" => TokenKind::Conjecture,
                "given" => TokenKind::Given,
                "where" => TokenKind::Where,
                "when" => TokenKind::When,
                "assume" => TokenKind::Assume,
                "show" => TokenKind::Show,
                "proof" => TokenKind::Proof,
                "claim" => TokenKind::Claim,
                "by" => TokenKind::By,
                "conclude" => TokenKind::Conclude,
                "end" => TokenKind::End,
                "if" => TokenKind::If,
                "then" => TokenKind::Then,
                "else" => TokenKind::Else,
                "and" => TokenKind::And,
                "or" => TokenKind::Or,
                "not" => TokenKind::Not,
                "implies" => TokenKind::Implies,
                "true" => TokenKind::True,
                "false" => TokenKind::False,
                _ => TokenKind::Ident(word.to_string()),
            };
            tokens.push(Token {
                kind,
                span: Span::new(start, i, line, start_col),
            });
            continue;
        }

        // Unexpected UTF-8 char
        let ch = source[i..].chars().next().unwrap_or('?');
        let ch_len = ch.len_utf8();
        let span = Span::new(start, start + ch_len, line, start_col);
        return Err(Diagnostic::error(
            "EFM0001",
            format!("unexpected character `{}`", ch),
            span,
            "invalid token",
        ));
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span::new(len, len, line, col),
    });
    Ok(tokens)
}
