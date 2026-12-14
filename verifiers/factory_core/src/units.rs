//! The units of a quantity. scripts/aqc/CONTRACT.md, the part Units, and scripts/aqc/units.py, which holds the same
//! table. A quantity of a check is a number and 1 unit of this table, like 2.5 h or 12.5 mg_L. A reply passes with the
//! value in that unit, or in another unit of the same kind, like 9000 s or 12500 ug/L. A unit of another kind never
//! matches, so a molarity never stands for a mass concentration, and a gram never for a liter. Design issue 2.

use crate::dec::Dec;

/// A unit. A value v in it is v times factor, plus offset, in the base unit of its kind.
pub struct Unit {
    pub name: &'static str,
    pub kind: &'static str,
    pub factor: &'static str,
    pub offset: &'static str,
    /// The other ways a reply may write it. The match keeps the case, since mM and M differ.
    pub aliases: &'static [&'static str],
}

pub const UNITS: &[Unit] = &[
    Unit { name: "s", kind: "time", factor: "1", offset: "0", aliases: &["sec", "secs", "second", "seconds"] },
    Unit { name: "min", kind: "time", factor: "60", offset: "0", aliases: &["mins", "minute", "minutes"] },
    Unit { name: "h", kind: "time", factor: "3600", offset: "0", aliases: &["hr", "hrs", "hour", "hours"] },
    Unit { name: "d", kind: "time", factor: "86400", offset: "0", aliases: &["day", "days"] },
    Unit { name: "ug", kind: "mass", factor: "0.000001", offset: "0", aliases: &["mcg", "microgram", "micrograms"] },
    Unit { name: "mg", kind: "mass", factor: "0.001", offset: "0", aliases: &["milligram", "milligrams"] },
    Unit { name: "g", kind: "mass", factor: "1", offset: "0", aliases: &["gram", "grams"] },
    Unit { name: "kg", kind: "mass", factor: "1000", offset: "0", aliases: &["kilogram", "kilograms"] },
    Unit { name: "uL", kind: "volume", factor: "0.000001", offset: "0", aliases: &["microliter", "microliters"] },
    Unit { name: "mL", kind: "volume", factor: "0.001", offset: "0", aliases: &["milliliter", "milliliters"] },
    Unit { name: "L", kind: "volume", factor: "1", offset: "0", aliases: &["liter", "liters"] },
    Unit { name: "ug_L", kind: "concentration", factor: "0.001", offset: "0", aliases: &["ug/L", "ppb"] },
    Unit { name: "mg_L", kind: "concentration", factor: "1", offset: "0", aliases: &["mg/L", "ppm"] },
    Unit { name: "g_L", kind: "concentration", factor: "1000", offset: "0", aliases: &["g/L"] },
    Unit { name: "uM", kind: "molarity", factor: "0.000001", offset: "0", aliases: &["micromolar"] },
    Unit { name: "mM", kind: "molarity", factor: "0.001", offset: "0", aliases: &["millimolar"] },
    Unit { name: "M", kind: "molarity", factor: "1", offset: "0", aliases: &["mol/L", "molar"] },
    Unit { name: "K", kind: "temperature", factor: "1", offset: "0", aliases: &["kelvin"] },
    Unit { name: "degC", kind: "temperature", factor: "1", offset: "273.15", aliases: &["C", "celsius"] },
    Unit { name: "nm", kind: "wavelength", factor: "1", offset: "0", aliases: &["nanometer", "nanometers"] },
    Unit { name: "um", kind: "wavelength", factor: "1000", offset: "0", aliases: &["micron", "microns", "micrometer", "micrometers"] },
    Unit { name: "uS_cm", kind: "conductivity", factor: "1", offset: "0", aliases: &["uS/cm"] },
    Unit { name: "mS_cm", kind: "conductivity", factor: "1000", offset: "0", aliases: &["mS/cm"] },
    Unit { name: "NTU", kind: "turbidity", factor: "1", offset: "0", aliases: &["ntu"] },
    Unit { name: "pH", kind: "acidity", factor: "1", offset: "0", aliases: &["ph"] },
];

/// The unit a check names, by its name in the table.
pub fn unit(name: &str) -> Option<&'static Unit> {
    UNITS.iter().find(|u| u.name == name)
}

/// The unit a reply writes, by its name or an alias.
pub fn written_unit(word: &str) -> Option<&'static Unit> {
    UNITS.iter().find(|u| u.name == word || u.aliases.contains(&word))
}

/// The units of the same kind as the unit named, the unit itself first.
pub fn equivalents(name: &str) -> Vec<&'static Unit> {
    let Some(u) = unit(name) else { return Vec::new() };
    let mut out = vec![u];
    out.extend(UNITS.iter().filter(|o| o.kind == u.kind && o.name != u.name));
    out
}

fn d(text: &str) -> Dec {
    Dec::parse(text).expect("a unit constant")
}

/// The value v in the unit from, written in the unit to. None when the kinds differ.
pub fn convert(v: &Dec, from: &str, to: &str) -> Option<Dec> {
    let (f, t) = (unit(from)?, unit(to)?);
    if f.kind != t.kind {
        return None;
    }
    if f.name == t.name {
        return Some(v.clone());
    }
    let base = v.mul(&d(f.factor)).add(&d(f.offset));
    base.sub(&d(t.offset)).div(&d(t.factor))
}

/// Half of the last place of a number written with the given places, like 0.05 for 1 place.
pub fn half_place(places: i64) -> Dec {
    d(&format!("5E{}", -(places + 1)))
}

fn abs(x: &Dec) -> Dec {
    if x.cmp_value(&Dec::zero()) == std::cmp::Ordering::Less { x.neg() } else { x.clone() }
}

/// A value got, written with got_places in the unit got_unit, against the value want of a check in want_unit, written
/// with want_places. In the same unit it matches as a number matches. In another unit of the same kind it matches when
/// the 2 values agree inside the rounding of each, half a last place of the check plus half a last place of the reply,
/// in the unit of the check. So 9000 s and 150 min both match 2.5 h, and 1.5 g_L never matches 1.5 mg_L.
pub fn quantity_matches(got: &Dec, got_places: i64, got_unit: &str, want: &Dec, want_places: i64, want_unit: &str) -> bool {
    if got_unit == want_unit {
        return got.eq_value(want) || got.round_half_up(want_places).eq_value(want);
    }
    let Some(v) = convert(got, got_unit, want_unit) else { return false };
    if v.round_half_up(want_places).eq_value(want) {
        return true;
    }
    let (Some(f), Some(t)) = (unit(got_unit), unit(want_unit)) else { return false };
    let slack = half_place(want_places).add(&half_place(got_places).mul(&d(f.factor)).div(&d(t.factor)).unwrap_or_else(Dec::zero));
    abs(&v.sub(want)).cmp_value(&slack) != std::cmp::Ordering::Greater
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(t: &str) -> Dec {
        Dec::parse(t).unwrap()
    }

    #[test]
    fn units_of_a_kind_convert_and_other_kinds_do_not() {
        assert!(convert(&n("2.5"), "h", "s").unwrap().eq_value(&n("9000")));
        assert!(convert(&n("25"), "degC", "K").unwrap().eq_value(&n("298.15")));
        assert!(convert(&n("1500"), "ug_L", "mg_L").unwrap().eq_value(&n("1.5")));
        assert!(convert(&n("1"), "mM", "mg_L").is_none());
        assert!(convert(&n("1"), "g", "mL").is_none());
    }

    #[test]
    fn a_value_in_an_equivalent_unit_matches_and_a_wrong_unit_fails() {
        assert!(quantity_matches(&n("9000"), 0, "s", &n("2.5"), 1, "h"));
        assert!(quantity_matches(&n("150"), 0, "min", &n("2.5"), 1, "h"));
        assert!(quantity_matches(&n("2500"), 0, "ug_L", &n("2.50"), 2, "mg_L"));
        assert!(!quantity_matches(&n("2.50"), 2, "ug_L", &n("2.50"), 2, "mg_L"));
        assert!(!quantity_matches(&n("2500"), 0, "mg_L", &n("2.50"), 2, "mg_L"));
        assert!(quantity_matches(&n("298.15"), 2, "K", &n("25.0"), 1, "degC"));
        assert!(!quantity_matches(&n("25.0"), 1, "K", &n("25.0"), 1, "degC"));
        assert!(!quantity_matches(&n("9400"), 0, "s", &n("2.5"), 1, "h"));
    }
}
