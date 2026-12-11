//! A small backtracking regular expression engine, ASCII only. It reads the patterns of the Python reference in
//! scripts/aqc as they are, so the core matches the same text in the same way, greedy and lazy repeats included. It
//! knows classes, the escapes \d \s \w and literal escapes, the repeats * + ? {n} {n,m} and their lazy forms,
//! groups (?: ) and (?P<name> ), alternation, ^ and $, and the lookarounds (?! ) and (?<! ).

use std::collections::BTreeMap;

#[derive(Clone, Debug)]
enum Node {
    Lit(char),
    Any,
    Class { neg: bool, ranges: Vec<(char, char)> },
    Group { alt: Vec<Vec<Node>>, cap: Option<usize> },
    Repeat { node: Box<Node>, min: usize, max: Option<usize>, lazy: bool },
    Start,
    End,
    Ahead { neg: bool, alt: Vec<Vec<Node>> },
    Behind { neg: bool, alt: Vec<Vec<Node>> },
}

#[derive(Clone, Debug)]
pub struct Regex {
    alt: Vec<Vec<Node>>,
    names: BTreeMap<String, usize>,
    groups: usize,
}

pub type Caps = Vec<Option<(usize, usize)>>;

/// A match. text holds the chars of the whole input.
#[derive(Clone, Debug)]
pub struct Match<'a> {
    text: &'a [char],
    pub start: usize,
    pub end: usize,
    caps: Caps,
    names: &'a BTreeMap<String, usize>,
}

impl<'a> Match<'a> {
    pub fn as_string(&self) -> String {
        self.text[self.start..self.end].iter().collect()
    }

    pub fn group(&self, i: usize) -> Option<String> {
        self.caps.get(i).copied().flatten().map(|(a, b)| self.text[a..b].iter().collect())
    }

    pub fn name(&self, n: &str) -> Option<String> {
        self.names.get(n).and_then(|i| self.group(*i))
    }

    /// Each named group that took part, by name.
    pub fn named(&self) -> BTreeMap<String, String> {
        self.names.iter().filter_map(|(k, i)| self.group(*i).map(|v| (k.clone(), v))).collect()
    }
}

impl Regex {
    pub fn new(pattern: &str) -> Result<Regex, String> {
        let chars: Vec<char> = pattern.chars().collect();
        let mut p = PatParser { s: &chars, i: 0, groups: 0, names: BTreeMap::new() };
        let alt = p.alt()?;
        if p.i != chars.len() {
            return Err(format!("the pattern has an unmatched ) at {}", p.i));
        }
        Ok(Regex { alt, names: p.names, groups: p.groups })
    }

    /// The first match that starts at start, in the order Python tries them.
    pub fn match_at<'a>(&'a self, text: &'a [char], start: usize) -> Option<Match<'a>> {
        let mut caps: Caps = vec![None; self.groups + 1];
        let mut found: Option<(usize, Caps)> = None;
        let m = Matcher { s: text };
        m.alt(&self.alt, start, &mut caps, &mut |p, c| {
            found = Some((p, c.clone()));
            true
        });
        let (end, mut caps) = found?;
        caps[0] = Some((start, end));
        Some(Match { text, start, end, caps, names: &self.names })
    }

    /// The match of the whole text, as Python re.match does with a pattern that holds ^ and $.
    pub fn match_whole<'a>(&'a self, text: &'a [char]) -> Option<Match<'a>> {
        self.match_at(text, 0)
    }

    /// The first match anywhere, as Python re.search does.
    pub fn search<'a>(&'a self, text: &'a [char]) -> Option<Match<'a>> {
        (0..=text.len()).find_map(|i| self.match_at(text, i))
    }

    /// Each match that does not overlap the one before, left to right, as Python re.finditer does.
    pub fn find_all<'a>(&'a self, text: &'a [char]) -> Vec<Match<'a>> {
        let mut out = Vec::new();
        let mut i = 0;
        while i <= text.len() {
            match self.match_at(text, i) {
                Some(m) => {
                    i = if m.end == m.start { m.end + 1 } else { m.end };
                    out.push(m);
                }
                None => i += 1,
            }
        }
        out
    }
}

/// The text with each character that a pattern reads as special escaped, as Python re.escape does for ASCII.
pub fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if !(c.is_ascii_alphanumeric() || c == '_') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

struct PatParser<'a> {
    s: &'a [char],
    i: usize,
    groups: usize,
    names: BTreeMap<String, usize>,
}

impl PatParser<'_> {
    fn peek(&self) -> Option<char> {
        self.s.get(self.i).copied()
    }

    fn starts(&self, word: &str) -> bool {
        let w: Vec<char> = word.chars().collect();
        self.s.len() >= self.i + w.len() && self.s[self.i..self.i + w.len()] == w[..]
    }

    fn alt(&mut self) -> Result<Vec<Vec<Node>>, String> {
        let mut out = vec![self.seq()?];
        while self.peek() == Some('|') {
            self.i += 1;
            out.push(self.seq()?);
        }
        Ok(out)
    }

    fn seq(&mut self) -> Result<Vec<Node>, String> {
        let mut out = Vec::new();
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            let atom = self.atom()?;
            let atom = self.repeat(atom)?;
            out.push(atom);
        }
        Ok(out)
    }

    fn repeat(&mut self, atom: Node) -> Result<Node, String> {
        let (min, max) = match self.peek() {
            Some('*') => {
                self.i += 1;
                (0, None)
            }
            Some('+') => {
                self.i += 1;
                (1, None)
            }
            Some('?') => {
                self.i += 1;
                (0, Some(1))
            }
            Some('{') => {
                let close = self.s[self.i..].iter().position(|c| *c == '}').ok_or("a { has no }")? + self.i;
                let body: String = self.s[self.i + 1..close].iter().collect();
                self.i = close + 1;
                let mut parts = body.splitn(2, ',');
                let lo: usize = parts.next().unwrap_or("").trim().parse().map_err(|_| "a bad {n,m}")?;
                let hi = match parts.next() {
                    None => Some(lo),
                    Some(h) if h.trim().is_empty() => None,
                    Some(h) => Some(h.trim().parse().map_err(|_| "a bad {n,m}")?),
                };
                (lo, hi)
            }
            _ => return Ok(atom),
        };
        let lazy = if self.peek() == Some('?') {
            self.i += 1;
            true
        } else {
            false
        };
        Ok(Node::Repeat { node: Box::new(atom), min, max, lazy })
    }

    fn atom(&mut self) -> Result<Node, String> {
        let c = self.peek().ok_or("the pattern ends early")?;
        self.i += 1;
        match c {
            '.' => Ok(Node::Any),
            '^' => Ok(Node::Start),
            '$' => Ok(Node::End),
            '[' => self.class(),
            '\\' => self.escaped(),
            '(' => {
                if self.starts("?:") {
                    self.i += 2;
                    let alt = self.alt()?;
                    self.close()?;
                    Ok(Node::Group { alt, cap: None })
                } else if self.starts("?P<") {
                    self.i += 3;
                    let end = self.s[self.i..].iter().position(|c| *c == '>').ok_or("a group name has no >")? + self.i;
                    let name: String = self.s[self.i..end].iter().collect();
                    self.i = end + 1;
                    self.groups += 1;
                    let idx = self.groups;
                    self.names.insert(name, idx);
                    let alt = self.alt()?;
                    self.close()?;
                    Ok(Node::Group { alt, cap: Some(idx) })
                } else if self.starts("?!") || self.starts("?=") {
                    let neg = self.starts("?!");
                    self.i += 2;
                    let alt = self.alt()?;
                    self.close()?;
                    Ok(Node::Ahead { neg, alt })
                } else if self.starts("?<!") || self.starts("?<=") {
                    let neg = self.starts("?<!");
                    self.i += 3;
                    let alt = self.alt()?;
                    self.close()?;
                    Ok(Node::Behind { neg, alt })
                } else {
                    self.groups += 1;
                    let idx = self.groups;
                    let alt = self.alt()?;
                    self.close()?;
                    Ok(Node::Group { alt, cap: Some(idx) })
                }
            }
            c => Ok(Node::Lit(c)),
        }
    }

    fn close(&mut self) -> Result<(), String> {
        if self.peek() != Some(')') {
            return Err("a group has no )".into());
        }
        self.i += 1;
        Ok(())
    }

    fn escaped(&mut self) -> Result<Node, String> {
        let e = self.peek().ok_or("the pattern ends in \\")?;
        self.i += 1;
        Ok(match e {
            'd' => Node::Class { neg: false, ranges: vec![('0', '9')] },
            's' => Node::Class { neg: false, ranges: space_ranges() },
            'w' => Node::Class { neg: false, ranges: word_ranges() },
            'D' => Node::Class { neg: true, ranges: vec![('0', '9')] },
            'S' => Node::Class { neg: true, ranges: space_ranges() },
            'W' => Node::Class { neg: true, ranges: word_ranges() },
            'n' => Node::Lit('\n'),
            't' => Node::Lit('\t'),
            'r' => Node::Lit('\r'),
            c => Node::Lit(c),
        })
    }

    fn class(&mut self) -> Result<Node, String> {
        let neg = if self.peek() == Some('^') {
            self.i += 1;
            true
        } else {
            false
        };
        let mut ranges = Vec::new();
        let mut first = true;
        loop {
            let c = self.peek().ok_or("a [ has no ]")?;
            if c == ']' && !first {
                self.i += 1;
                break;
            }
            first = false;
            self.i += 1;
            let lo = if c == '\\' {
                let e = self.peek().ok_or("a class ends in \\")?;
                self.i += 1;
                match e {
                    'd' => {
                        ranges.push(('0', '9'));
                        continue;
                    }
                    's' => {
                        ranges.extend(space_ranges());
                        continue;
                    }
                    'w' => {
                        ranges.extend(word_ranges());
                        continue;
                    }
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    e => e,
                }
            } else {
                c
            };
            if self.peek() == Some('-') && self.s.get(self.i + 1).map_or(false, |n| *n != ']') {
                self.i += 1;
                let mut hi = self.peek().ok_or("a range has no end")?;
                self.i += 1;
                if hi == '\\' {
                    hi = self.peek().ok_or("a range ends in \\")?;
                    self.i += 1;
                }
                ranges.push((lo, hi));
            } else {
                ranges.push((lo, lo));
            }
        }
        Ok(Node::Class { neg, ranges })
    }
}

fn space_ranges() -> Vec<(char, char)> {
    vec![(' ', ' '), ('\t', '\r')]
}

fn word_ranges() -> Vec<(char, char)> {
    vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')]
}

struct Matcher<'a> {
    s: &'a [char],
}

type Cont<'k> = dyn FnMut(usize, &mut Caps) -> bool + 'k;

impl Matcher<'_> {
    fn one(&self, node: &Node, pos: usize) -> bool {
        let Some(&c) = self.s.get(pos) else { return false };
        match node {
            Node::Lit(l) => c == *l,
            Node::Any => c != '\n',
            Node::Class { neg, ranges } => ranges.iter().any(|(a, b)| *a <= c && c <= *b) != *neg,
            _ => false,
        }
    }

    fn alt(&self, alt: &[Vec<Node>], pos: usize, caps: &mut Caps, k: &mut Cont) -> bool {
        for seq in alt {
            let saved = caps.clone();
            if self.seq(seq, pos, caps, k) {
                return true;
            }
            *caps = saved;
        }
        false
    }

    fn seq(&self, seq: &[Node], pos: usize, caps: &mut Caps, k: &mut Cont) -> bool {
        let Some((node, rest)) = seq.split_first() else { return k(pos, caps) };
        match node {
            Node::Lit(_) | Node::Any | Node::Class { .. } => self.one(node, pos) && self.seq(rest, pos + 1, caps, k),
            Node::Start => pos == 0 && self.seq(rest, pos, caps, k),
            Node::End => {
                let at_end = pos == self.s.len() || (pos + 1 == self.s.len() && self.s[pos] == '\n');
                at_end && self.seq(rest, pos, caps, k)
            }
            Node::Group { alt, cap } => {
                let cap = *cap;
                self.alt(alt, pos, caps, &mut |p, c: &mut Caps| {
                    let old = cap.map(|i| c[i]);
                    if let Some(i) = cap {
                        c[i] = Some((pos, p));
                    }
                    if self.seq(rest, p, c, k) {
                        return true;
                    }
                    if let (Some(i), Some(o)) = (cap, old) {
                        c[i] = o;
                    }
                    false
                })
            }
            Node::Repeat { node, min, max, lazy } => self.repeat(node, *min, *max, *lazy, 0, pos, rest, caps, k),
            Node::Ahead { neg, alt } => {
                let mut probe = caps.clone();
                let hit = self.alt(alt, pos, &mut probe, &mut |_, _| true);
                if hit == *neg {
                    return false;
                }
                if !*neg {
                    *caps = probe;
                }
                self.seq(rest, pos, caps, k)
            }
            Node::Behind { neg, alt } => {
                let hit = (0..=pos).any(|start| {
                    let mut probe = caps.clone();
                    self.alt(alt, start, &mut probe, &mut |p, _| p == pos)
                });
                hit != *neg && self.seq(rest, pos, caps, k)
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn repeat(&self, node: &Node, min: usize, max: Option<usize>, lazy: bool, count: usize, pos: usize,
              rest: &[Node], caps: &mut Caps, k: &mut Cont) -> bool {
        if count < min {
            return self.repeat_more(node, min, max, lazy, count, pos, rest, caps, k);
        }
        let saved = caps.clone();
        if lazy {
            if self.seq(rest, pos, caps, k) {
                return true;
            }
            *caps = saved;
            self.repeat_more(node, min, max, lazy, count, pos, rest, caps, k)
        } else {
            if self.repeat_more(node, min, max, lazy, count, pos, rest, caps, k) {
                return true;
            }
            *caps = saved;
            self.seq(rest, pos, caps, k)
        }
    }

    /// One more pass of the repeated node, then the rest of the repeat.
    #[allow(clippy::too_many_arguments)]
    fn repeat_more(&self, node: &Node, min: usize, max: Option<usize>, lazy: bool, count: usize, pos: usize,
                   rest: &[Node], caps: &mut Caps, k: &mut Cont) -> bool {
        if !max.map_or(true, |m| count < m) {
            return false;
        }
        let one = [node.clone()];
        self.seq(&one, pos, caps, &mut |p, c: &mut Caps| {
            // A repeat that takes nothing once it has its minimum stops, as in Python.
            if p == pos && count >= min {
                return false;
            }
            self.repeat(node, min, max, lazy, count + 1, p, rest, c, k)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    #[test]
    fn lazy_and_greedy_differ() {
        let t = chars("Field a in b.csv in world/x/y is 1.");
        let lazy = Regex::new(r"^Field (?P<f>\w+) in (?P<n>[A-Za-z0-9_.]+) in (?P<d>world/[a-z/]*?) is (?P<v>[0-9]+)\.$").unwrap();
        let m = lazy.match_whole(&t).unwrap();
        assert_eq!(m.name("d").as_deref(), Some("world/x/y"));
        assert_eq!(m.name("v").as_deref(), Some("1"));
    }

    #[test]
    fn lookarounds_and_find_all() {
        let re = Regex::new(r"(?<![0-9A-Za-z_.,])(-?(?:[0-9]{1,3}(?:,[0-9]{3})+|[0-9]+)(?:\.[0-9]+)?)(?![0-9A-Za-z_])").unwrap();
        let t = chars("from 1,040.00 to 1060 USD, not A8950 or 12.5a.");
        let got: Vec<String> = re.find_all(&t).iter().map(|m| m.group(1).unwrap()).collect();
        assert_eq!(got, vec!["1,040.00", "1060", "12"]);
    }

    #[test]
    fn negated_classes() {
        let re = Regex::new(r"^Arrives as\. (world/\S+?)\.?\s*$").unwrap();
        let t = chars("Arrives as. world/inbox/m001.md");
        assert_eq!(re.match_whole(&t).unwrap().group(1).as_deref(), Some("world/inbox/m001.md"));
        let re = Regex::new(r"^\D+\W\w$").unwrap();
        assert!(re.match_whole(&chars("ab-c")).is_some());
        assert!(re.match_whole(&chars("a1-c")).is_none());
    }

    #[test]
    fn escape_marks_specials() {
        assert_eq!(escape("-1,040.5"), "\\-1\\,040\\.5");
    }
}
