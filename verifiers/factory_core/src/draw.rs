//! Draws for variations, and the scan for old values. scripts/aqc/CONTRACT.md, the parts Draws and The value scan.
//! scripts/aqc/variation.py is the reference.

use crate::dec::{Dec, Rounding};
use crate::sha256::digest;

/// The key of the stream of 1 seed in 1 run, SHA256 of the run seed, a 0 byte, and the seed ID.
pub fn stream_key(run_seed: &str, seed_id: &str) -> [u8; 32] {
    let mut data = run_seed.as_bytes().to_vec();
    data.push(0);
    data.extend_from_slice(seed_id.as_bytes());
    digest(&data)
}

/// The stream as whole numbers of 64 bits, 4 to a block. Block i is SHA256 of the key and i as 8 bytes, high byte
/// first.
pub struct Stream {
    key: [u8; 32],
    block: u64,
    words: Vec<u64>,
}

impl Stream {
    pub fn new(key: [u8; 32]) -> Stream {
        Stream { key, block: 0, words: Vec::new() }
    }

    pub fn next_word(&mut self) -> u64 {
        if self.words.is_empty() {
            let mut data = self.key.to_vec();
            data.extend_from_slice(&self.block.to_be_bytes());
            self.block += 1;
            let b = digest(&data);
            // Kept in reverse, so pop gives them in order.
            self.words = (0..4).rev().map(|j| u64::from_be_bytes(b[8 * j..8 * j + 8].try_into().expect("8 bytes"))).collect();
        }
        self.words.pop().expect("a word")
    }

    /// A whole number from 0 to n minus 1, by rejection, so each is as likely as any other.
    pub fn below(&mut self, n: u64) -> u64 {
        assert!(n >= 1, "n must be 1 or more");
        let limit: u128 = ((1u128 << 64) / n as u128) * n as u128;
        loop {
            let w = self.next_word();
            if (w as u128) < limit {
                return w % n;
            }
        }
    }

    /// From, plus Step times a draw from 0 to the count of steps in the range.
    pub fn draw_number(&mut self, lo: &str, hi: &str, step: &str) -> Option<Dec> {
        let (lo, hi, step) = (Dec::parse(lo)?, Dec::parse(hi)?, Dec::parse(step)?);
        let count = hi.sub(&lo).div(&step)?.to_int() + 1;
        if count < 1 {
            return None;
        }
        let k = self.below(count as u64);
        Some(lo.add(&step.mul(&Dec::from_u64(k))))
    }
}

/// The texts a number may be written as on a surface. As written, with its trailing zeros dropped, with 2 places, and
/// each of those with a comma between groups of 3 digits. Sorted.
pub fn written_forms(value: &str) -> Vec<String> {
    let Some(v) = Dec::parse(value) else { return Vec::new() };
    let plain = v.to_plain();
    let mut bases = vec![plain.clone(), v.quantize(2, Rounding::HalfEven).to_plain()];
    let trimmed = if plain.contains('.') { plain.trim_end_matches('0').trim_end_matches('.').to_string() } else { plain };
    bases.push(trimmed);
    let mut out: Vec<String> = Vec::new();
    for b in bases {
        out.push(b.clone());
        let (sign, digits) = match b.strip_prefix('-') {
            Some(d) => ("-", d),
            None => ("", b.as_str()),
        };
        let (whole, frac) = match digits.split_once('.') {
            Some((w, f)) => (w, Some(f)),
            None => (digits, None),
        };
        if whole.len() > 3 {
            let mut groups = Vec::new();
            let mut w = whole;
            while !w.is_empty() {
                let cut = w.len().saturating_sub(3);
                groups.insert(0, &w[cut..]);
                w = &w[..cut];
            }
            let frac = frac.filter(|f| !f.is_empty()).map(|f| format!(".{}", f)).unwrap_or_default();
            out.push(format!("{}{}{}", sign, groups.join(","), frac));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// True when the text still states the old value in any written form, as a whole number token. A form counts where it
/// is not preceded by a digit, a letter, an underscore, a point, or a comma, and not followed by a digit, a letter, or
/// an underscore, or by a point or a comma and then a digit. This is the pattern of scripts/aqc/variation.py, checked
/// at each place the form starts, overlaps included, without the pattern engine, so a large surface scans fast.
pub fn mentions_old(text: &str, value: &str) -> bool {
    scan(text, value, false)
}

/// True when the text states the value as a fact, for the leak scan of the gates Bound and Hardened. It is
/// mentions_old, but a form that is only a part of a date, like 13 in 2024/12/13 or 2024/12, or of a time, like 10 in
/// 10:15, does not count. On a real world a small count or a day sits in the dates and times of many files by chance,
/// so the leak scan would reject a sound seed. The same value stated on its own, like 13 days, still counts. Design
/// issue 16.
pub fn states_as_fact(text: &str, value: &str) -> bool {
    scan(text, value, true)
}

/// True when the token of digits, slashes, and colons from l to r is a date YYYY/MM/DD or YYYY/MM, or a time HH:MM or
/// HH:MM:SS.
fn date_or_time(token: &[u8]) -> bool {
    let all_digits = |p: &[u8], lo: usize, hi: usize| p.len() >= lo && p.len() <= hi && p.iter().all(|b| b.is_ascii_digit());
    let slash: Vec<&[u8]> = token.split(|&b| b == b'/').collect();
    let colon: Vec<&[u8]> = token.split(|&b| b == b':').collect();
    if slash.len() >= 2 && colon.len() == 1 {
        return slash.len() <= 3 && all_digits(slash[0], 4, 4) && slash[1..].iter().all(|p| all_digits(p, 1, 2));
    }
    if colon.len() >= 2 && slash.len() == 1 {
        return colon.len() <= 3 && all_digits(colon[0], 1, 2) && colon[1..].iter().all(|p| all_digits(p, 2, 2));
    }
    false
}

fn scan(text: &str, value: &str, skip_date_time: bool) -> bool {
    let t = text.as_bytes();
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let part = |b: u8| b.is_ascii_digit() || b == b'/' || b == b':';
    written_forms(value).iter().any(|form| {
        let f = form.as_bytes();
        if f.is_empty() || f.len() > t.len() {
            return false;
        }
        (0..=t.len() - f.len()).any(|i| {
            if &t[i..i + f.len()] != f {
                return false;
            }
            if skip_date_time {
                let (mut l, mut r) = (i, i + f.len());
                while l > 0 && part(t[l - 1]) {
                    l -= 1;
                }
                while r < t.len() && part(t[r]) {
                    r += 1;
                }
                if (l < i || r > i + f.len()) && date_or_time(&t[l..r]) {
                    return false;
                }
            }
            if i > 0 && (word(t[i - 1]) || t[i - 1] == b'.' || t[i - 1] == b',') {
                return false;
            }
            let j = i + f.len();
            match t.get(j) {
                None => true,
                Some(&b) if word(b) => false,
                Some(&b) if b == b'.' || b == b',' => !t.get(j + 1).is_some_and(|c| c.is_ascii_digit()),
                Some(_) => true,
            }
        })
    })
}
