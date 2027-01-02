#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub col: usize,
}

impl Span {
    pub fn new(start: usize, end: usize, line: usize, col: usize) -> Self {
        Self { start, end, line, col }
    }

    pub fn merge(a: Span, b: Span) -> Self {
        Self {
            start: a.start.min(b.start),
            end: a.end.max(b.end),
            line: a.line,
            col: a.col,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub message: String,
    pub span: Span,
    pub label: String,
    pub notes: Vec<String>,
    pub help: Option<String>,
}

impl Diagnostic {
    pub fn error(code: &'static str, message: impl Into<String>, span: Span, label: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Error,
            message: message.into(),
            span,
            label: label.into(),
            notes: Vec::new(),
            help: None,
        }
    }

    pub fn warning(code: &'static str, message: impl Into<String>, span: Span, label: impl Into<String>) -> Self {
        Self {
            code,
            severity: Severity::Warning,
            message: message.into(),
            span,
            label: label.into(),
            notes: Vec::new(),
            help: None,
        }
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }
}

pub fn render_diagnostic(filename: &str, source: &str, diag: &Diagnostic) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "{}[{}]: {}\n",
        diag.severity.as_str(),
        diag.code,
        diag.message
    ));

    let line_num = diag.span.line.max(1);
    let col_num = diag.span.col.max(1);
    let line_str = line_num.to_string();
    let pad = " ".repeat(line_str.len());

    out.push_str(&format!("{} --> {}:{}:{}\n", pad, filename, line_num, col_num));

    let line_text = source
        .lines()
        .nth(line_num - 1)
        .unwrap_or("");
    let line_chars = line_text.chars().count();
    let col_idx = col_num.saturating_sub(1).min(line_chars);
    let raw_len = diag.span.end.saturating_sub(diag.span.start).max(1);
    let max_len = line_chars.saturating_sub(col_idx).max(1);
    let caret_len = raw_len.min(max_len).max(1);

    out.push_str(&format!("{} |\n", pad));
    out.push_str(&format!("{} | {}\n", line_str, line_text));
    out.push_str(&format!(
        "{} | {}{} {}\n",
        pad,
        " ".repeat(col_idx),
        "^".repeat(caret_len),
        diag.label
    ));

    if !diag.notes.is_empty() || diag.help.is_some() {
        out.push_str(&format!("{} |\n", pad));
    }
    for note in &diag.notes {
        out.push_str(&format!("{} = note: {}\n", pad, note));
    }
    if let Some(help) = &diag.help {
        out.push_str(&format!("{} = help: {}\n", pad, help));
    }

    out
}

pub fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
