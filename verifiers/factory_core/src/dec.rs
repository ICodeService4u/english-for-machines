//! Decimals, as scripts/aqc/CONTRACT.md, the part Numbers, sets them. Arithmetic keeps 28 significant digits and
//! rounds half to even, the default context of the Python decimal module. The exponent each operation gives, and the
//! text of a value, follow that module too, since the golden files compare the text.

use std::cmp::Ordering;

pub const PREC: usize = 28;

/// A decimal. coef holds the digits of the coefficient, most significant first, with no leading zero unless the
/// coefficient is 0. The value is coef times 10 to the power exp, negative when neg.
#[derive(Clone, Debug)]
pub struct Dec {
    pub neg: bool,
    pub coef: Vec<u8>,
    pub exp: i64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    HalfEven,
    HalfUp,
}

// ---------------------------------------------------------------- whole numbers as digit vectors

fn trim(mut d: Vec<u8>) -> Vec<u8> {
    let lead = d.iter().take_while(|x| **x == 0).count();
    d.drain(..lead.min(d.len().saturating_sub(1)));
    if d.is_empty() {
        d.push(0);
    }
    d
}

fn is_zero(d: &[u8]) -> bool {
    d.iter().all(|x| *x == 0)
}

fn cmp_int(a: &[u8], b: &[u8]) -> Ordering {
    let a = trim(a.to_vec());
    let b = trim(b.to_vec());
    a.len().cmp(&b.len()).then_with(|| a.cmp(&b))
}

fn add_int(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let (mut i, mut j, mut carry) = (a.len(), b.len(), 0u8);
    while i > 0 || j > 0 || carry > 0 {
        let x = if i > 0 { i -= 1; a[i] } else { 0 };
        let y = if j > 0 { j -= 1; b[j] } else { 0 };
        let s = x + y + carry;
        out.push(s % 10);
        carry = s / 10;
    }
    out.reverse();
    trim(out)
}

/// a minus b, for a at least b.
fn sub_int(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let (mut i, mut j, mut borrow) = (a.len(), b.len(), 0i8);
    while i > 0 {
        i -= 1;
        let y = if j > 0 { j -= 1; b[j] as i8 } else { 0 };
        let mut s = a[i] as i8 - y - borrow;
        if s < 0 {
            s += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        out.push(s as u8);
    }
    out.reverse();
    trim(out)
}

fn mul_int(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut acc = vec![0u32; a.len() + b.len()];
    for (i, x) in a.iter().enumerate().rev() {
        for (j, y) in b.iter().enumerate().rev() {
            acc[i + j + 1] += (*x as u32) * (*y as u32);
        }
    }
    for k in (1..acc.len()).rev() {
        let carry = acc[k] / 10;
        acc[k] %= 10;
        acc[k - 1] += carry;
    }
    trim(acc.into_iter().map(|x| x as u8).collect())
}

fn shift_int(a: &[u8], n: usize) -> Vec<u8> {
    if is_zero(a) {
        return vec![0];
    }
    let mut out = a.to_vec();
    out.extend(std::iter::repeat(0).take(n));
    out
}

/// (quotient, remainder) of a over b, b above 0.
fn divmod_int(a: &[u8], b: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut q = Vec::new();
    let mut r: Vec<u8> = vec![0];
    for d in a {
        r = add_int(&shift_int(&r, 1), &[*d]);
        let mut digit = 0;
        while cmp_int(&r, b) != Ordering::Less {
            r = sub_int(&r, b);
            digit += 1;
        }
        q.push(digit);
    }
    (trim(q), trim(r))
}

fn int_from_u64(n: u64) -> Vec<u8> {
    n.to_string().bytes().map(|b| b - b'0').collect()
}

// ---------------------------------------------------------------- the decimal type

impl Dec {
    pub fn zero() -> Dec {
        Dec { neg: false, coef: vec![0], exp: 0 }
    }

    pub fn from_u64(n: u64) -> Dec {
        Dec { neg: false, coef: int_from_u64(n), exp: 0 }
    }

    /// A decimal from text like -12.50 or 1E+2. None for text Python's Decimal would refuse.
    pub fn parse(text: &str) -> Option<Dec> {
        let t = text.trim();
        let (neg, body) = match t.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, t.strip_prefix('+').unwrap_or(t)),
        };
        let (mant, exp_part) = match body.find(['e', 'E']) {
            Some(i) => (&body[..i], Some(&body[i + 1..])),
            None => (body, None),
        };
        let (int_part, frac) = match mant.find('.') {
            Some(i) => (&mant[..i], &mant[i + 1..]),
            None => (mant, ""),
        };
        if int_part.is_empty() && frac.is_empty() {
            return None;
        }
        if !int_part.chars().chain(frac.chars()).all(|c| c.is_ascii_digit()) {
            return None;
        }
        let mut exp = -(frac.len() as i64);
        if let Some(e) = exp_part {
            exp += e.parse::<i64>().ok()?;
        }
        let digits: Vec<u8> = int_part.bytes().chain(frac.bytes()).map(|b| b - b'0').collect();
        Some(Dec { neg, coef: trim(digits), exp })
    }

    pub fn is_zero(&self) -> bool {
        is_zero(&self.coef)
    }

    /// Round to PREC digits, half to even, as Python's _fix does.
    fn fix(mut self) -> Dec {
        self.coef = trim(self.coef);
        if self.coef.len() > PREC {
            let drop = self.coef.len() - PREC;
            let up = round_up(&self.coef[..PREC], &self.coef[PREC..], self.neg, Rounding::HalfEven);
            let mut keep = self.coef[..PREC].to_vec();
            self.exp += drop as i64;
            if up {
                keep = add_int(&keep, &[1]);
                if keep.len() > PREC {
                    keep.pop();
                    self.exp += 1;
                }
            }
            self.coef = keep;
        }
        self
    }

    fn aligned(a: &Dec, b: &Dec) -> (Vec<u8>, Vec<u8>, i64) {
        let exp = a.exp.min(b.exp);
        (shift_int(&a.coef, (a.exp - exp) as usize), shift_int(&b.coef, (b.exp - exp) as usize), exp)
    }

    pub fn add(&self, other: &Dec) -> Dec {
        let (x, y, exp) = Dec::aligned(self, other);
        let (neg, coef) = if self.neg == other.neg {
            let neg = if is_zero(&x) && is_zero(&y) { self.neg && other.neg } else { self.neg };
            (neg, add_int(&x, &y))
        } else {
            match cmp_int(&x, &y) {
                Ordering::Equal => (false, vec![0]),
                Ordering::Greater => (self.neg, sub_int(&x, &y)),
                Ordering::Less => (other.neg, sub_int(&y, &x)),
            }
        };
        Dec { neg, coef, exp }.fix()
    }

    pub fn neg(&self) -> Dec {
        Dec { neg: !self.neg, ..self.clone() }
    }

    pub fn sub(&self, other: &Dec) -> Dec {
        self.add(&other.neg())
    }

    pub fn mul(&self, other: &Dec) -> Dec {
        Dec { neg: self.neg != other.neg, coef: mul_int(&self.coef, &other.coef), exp: self.exp + other.exp }.fix()
    }

    /// self over other, as Python's Decimal division does. None when other is 0.
    pub fn div(&self, other: &Dec) -> Option<Dec> {
        if other.is_zero() {
            return None;
        }
        let neg = self.neg != other.neg;
        if self.is_zero() {
            return Some(Dec { neg, coef: vec![0], exp: self.exp - other.exp }.fix());
        }
        let a = trim(self.coef.clone());
        let b = trim(other.coef.clone());
        let shift = b.len() as i64 - a.len() as i64 + PREC as i64 + 1;
        let mut exp = self.exp - other.exp - shift;
        let (mut coef, rem) = if shift >= 0 {
            divmod_int(&shift_int(&a, shift as usize), &b)
        } else {
            divmod_int(&a, &shift_int(&b, (-shift) as usize))
        };
        if !is_zero(&rem) {
            // Not exact. A last digit of 0 or 5 would hide the remainder from the rounding, so move it by 1.
            if matches!(coef.last(), Some(0) | Some(5)) {
                coef = add_int(&coef, &[1]);
            }
        } else {
            let ideal = self.exp - other.exp;
            while exp < ideal && coef.len() > 1 && coef.last() == Some(&0) {
                coef.pop();
                exp += 1;
            }
        }
        Some(Dec { neg, coef, exp }.fix())
    }

    /// The value with exactly n places, rounded half up or half to even, as Python's quantize does.
    pub fn quantize(&self, n: i64, mode: Rounding) -> Dec {
        let target = -n;
        if self.exp >= target {
            return Dec { neg: self.neg, coef: shift_int(&self.coef, (self.exp - target) as usize), exp: target };
        }
        let drop = (target - self.exp) as usize;
        let coef = trim(self.coef.clone());
        let (keep, gone) = if drop >= coef.len() {
            (vec![0u8], {
                let mut g = vec![0u8; drop - coef.len()];
                g.extend(coef.iter());
                g
            })
        } else {
            (coef[..coef.len() - drop].to_vec(), coef[coef.len() - drop..].to_vec())
        };
        let up = round_up(&keep, &gone, self.neg, mode);
        let keep = if up { add_int(&keep, &[1]) } else { trim(keep) };
        Dec { neg: self.neg, coef: keep, exp: target }
    }

    pub fn round_half_up(&self, places: i64) -> Dec {
        self.quantize(places, Rounding::HalfUp)
    }

    pub fn cmp_value(&self, other: &Dec) -> Ordering {
        let d = self.sub_exact(other);
        if d.is_zero() {
            Ordering::Equal
        } else if d.neg {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    }

    fn sub_exact(&self, other: &Dec) -> Dec {
        let (x, y, exp) = Dec::aligned(self, &other.neg());
        let o = other.neg();
        let (neg, coef) = if self.neg == o.neg {
            (self.neg, add_int(&x, &y))
        } else {
            match cmp_int(&x, &y) {
                Ordering::Equal => (false, vec![0]),
                Ordering::Greater => (self.neg, sub_int(&x, &y)),
                Ordering::Less => (o.neg, sub_int(&y, &x)),
            }
        };
        Dec { neg, coef, exp }
    }

    pub fn eq_value(&self, other: &Dec) -> bool {
        self.cmp_value(other) == Ordering::Equal
    }

    /// The count of places a number is written with.
    pub fn places_of(text: &str) -> i64 {
        text.split_once('.').map_or(0, |(_, f)| f.len() as i64)
    }

    /// The whole part, cut toward 0, as Python's int() of a Decimal.
    pub fn to_int(&self) -> i128 {
        let coef = trim(self.coef.clone());
        let digits: String = if self.exp >= 0 {
            coef.iter().map(|d| (b'0' + d) as char).chain(std::iter::repeat('0').take(self.exp as usize)).collect()
        } else {
            let cut = (-self.exp) as usize;
            if cut >= coef.len() {
                "0".into()
            } else {
                coef[..coef.len() - cut].iter().map(|d| (b'0' + d) as char).collect()
            }
        };
        let v: i128 = digits.parse().unwrap_or(0);
        if self.neg {
            -v
        } else {
            v
        }
    }

    /// The text Python's str() gives a Decimal.
    pub fn to_sci(&self) -> String {
        let coef: String = trim(self.coef.clone()).iter().map(|d| (b'0' + d) as char).collect();
        let sign = if self.neg { "-" } else { "" };
        let left = self.exp + coef.len() as i64;
        let dot = if self.exp <= 0 && left > -6 { left } else { 1 };
        let (int_part, frac) = if dot <= 0 {
            ("0".to_string(), format!(".{}{}", "0".repeat((-dot) as usize), coef))
        } else if dot as usize >= coef.len() {
            (format!("{}{}", coef, "0".repeat(dot as usize - coef.len())), String::new())
        } else {
            (coef[..dot as usize].to_string(), format!(".{}", &coef[dot as usize..]))
        };
        let exp = if left == dot { String::new() } else { format!("E{:+}", left - dot) };
        format!("{}{}{}{}", sign, int_part, frac, exp)
    }

    /// The text Python's format(value, "f") gives, with no exponent.
    pub fn to_plain(&self) -> String {
        let coef: String = trim(self.coef.clone()).iter().map(|d| (b'0' + d) as char).collect();
        let sign = if self.neg { "-" } else { "" };
        if self.exp >= 0 {
            let whole = if coef == "0" { "0".to_string() } else { format!("{}{}", coef, "0".repeat(self.exp as usize)) };
            return format!("{}{}", sign, whole);
        }
        let places = (-self.exp) as usize;
        let padded = format!("{}{}", "0".repeat(places.saturating_sub(coef.len() - 1)), coef);
        let split = padded.len() - places;
        format!("{}{}.{}", sign, &padded[..split], &padded[split..])
    }
}

/// True when dropping gone from the end of keep rounds keep up, by mode.
fn round_up(keep: &[u8], gone: &[u8], _neg: bool, mode: Rounding) -> bool {
    let Some((first, rest)) = gone.split_first() else { return false };
    let rest_zero = is_zero(rest);
    match first.cmp(&5) {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => match mode {
            Rounding::HalfUp => true,
            Rounding::HalfEven => !rest_zero || keep.last().map_or(false, |d| d % 2 == 1),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Dec {
        Dec::parse(s).unwrap()
    }

    #[test]
    fn text_is_python_text() {
        for s in ["1.920", "-0", "0.00", "1200", "-12.5", "0.0000001", "1E+2", "123456"] {
            assert_eq!(d(s).to_sci(), match s {
                "0.0000001" => "1E-7".to_string(),
                _ => s.to_string(),
            });
        }
    }

    #[test]
    fn division_is_python_division() {
        assert_eq!(d("1").div(&d("3")).unwrap().to_sci(), "0.3333333333333333333333333333");
        assert_eq!(d("4").div(&d("6")).unwrap().to_sci(), "0.6666666666666666666666666667");
        assert_eq!(d("5400.0").div(&d("1200")).unwrap().to_sci(), "4.5");
        assert_eq!(d("1.920").div(&d("1.920")).unwrap().to_sci(), "1");
        assert_eq!(d("6").div(&d("2")).unwrap().to_sci(), "3");
        assert_eq!(d("100").div(&d("4")).unwrap().to_sci(), "25");
    }

    #[test]
    fn rounding_half_up_and_even() {
        assert_eq!(d("2.675").round_half_up(2).to_sci(), "2.68");
        assert_eq!(d("-0.125").round_half_up(2).to_sci(), "-0.13");
        assert_eq!(d("0.125").quantize(2, Rounding::HalfEven).to_sci(), "0.12");
        assert_eq!(d("8950").quantize(2, Rounding::HalfEven).to_sci(), "8950.00");
        assert_eq!(d("-0.001").round_half_up(2).to_sci(), "-0.00");
    }

    #[test]
    fn plain_text() {
        assert_eq!(d("1E+2").to_plain(), "100");
        assert_eq!(d("0.05").to_plain(), "0.05");
        assert_eq!(d("-12345.5").to_plain(), "-12345.5");
    }
}
