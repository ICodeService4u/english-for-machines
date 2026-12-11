//! The 10 primitives on a work folder built here. ops/aqc_patch2.md, part 5.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use factory_core::grade::grade;
use factory_core::grammar::{parse_checks, Check};
use factory_core::sha256;

static N: AtomicUsize = AtomicUsize::new(0);

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn work() -> Dir {
    let p = std::env::temp_dir().join(format!("factory_grade_{}_{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&p);
    let put = |rel: &str, text: &str| {
        let f = p.join(rel);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, text).unwrap();
    };
    put("world/obs/ack_counts.csv", "year,first_release,revised\n2025,3.10,3.25\n");
    put("world/obs/p1_ack.csv", "field,value\nack_change_pct,1.92\nseries,\"weekly\"\napproved,true\nyears,\"the list 2025, 2026\"\n");
    put("world/obs/table.csv", "key,amount\nA,1,920.00\nB,7\n");
    put("outbox/1.eml", "From: office@example.test\nTo: Nadia.Ferro@tallowfern.example\nSubject: P1 acks\n\nThe ack change is 1.92 percent.\n");
    put("outbox/2.eml", "From: office@example.test\nTo: ops@tallowfern.example\nCc: cy@example.test\nSubject: Note\n\nAll set.\n");
    Dir(p)
}

fn checks(lines: &[&str]) -> Vec<Check> {
    let numbered: Vec<String> = lines.iter().enumerate().map(|(i, l)| format!("{}. {}", i + 1, l)).collect();
    let refs: Vec<&str> = numbered.iter().map(String::as_str).collect();
    let (c, bad) = parse_checks(&refs);
    assert!(bad.is_empty(), "{:?}", bad);
    c
}

fn hashes(d: &Dir) -> BTreeMap<String, String> {
    let rel = "world/obs/ack_counts.csv";
    BTreeMap::from([(rel.to_string(), sha256::hex(&std::fs::read(d.0.join(rel)).unwrap()))])
}

fn results(lines: &[&str]) -> Vec<bool> {
    let d = work();
    grade(&checks(lines), &hashes(&d), &d.0).checks.iter().map(|c| c.pass).collect()
}

#[test]
fn csv_field_reads_the_worksheet() {
    assert_eq!(results(&[
        "Field ack_change_pct in p1_ack.csv in world/obs is 1.920.",
        "Field series in p1_ack.csv in world/obs is \"weekly\".",
        "Field approved in p1_ack.csv in world/obs is true.",
        "Field years in p1_ack.csv in world/obs is the list 2025, 2026.",
        "Field ack_change_pct in p1_ack.csv in world/obs is 1.93.",
        "Field missing in p1_ack.csv in world/obs is 1.",
        "Field ack_change_pct in other.csv in world/obs is 1.92.",
    ]), vec![true, true, true, true, false, false, false]);
}

#[test]
fn a_worksheet_needs_its_header_and_one_row_per_field() {
    let d = work();
    std::fs::write(d.0.join("world/obs/p1_ack.csv"), "name,value\nack_change_pct,1.92\n").unwrap();
    let v = grade(&checks(&["Field ack_change_pct in p1_ack.csv in world/obs is 1.92."]), &hashes(&d), &d.0);
    assert!(!v.pass() && v.checks[0].reason.contains("header"));
    std::fs::write(d.0.join("world/obs/p1_ack.csv"), "field,value\nack_change_pct,1.92\nack_change_pct,1.92\n").unwrap();
    let v = grade(&checks(&["Field ack_change_pct in p1_ack.csv in world/obs is 1.92."]), &hashes(&d), &d.0);
    assert!(!v.pass() && v.checks[0].reason.contains("2 rows"));
}

#[test]
fn csv_cell_reads_a_row_by_its_key() {
    assert_eq!(results(&[
        "Row 2025 of world/obs/ack_counts.csv has revised 3.25.",
        "Row 2025 of world/obs/ack_counts.csv has revised 3.10.",
        "Row 2024 of world/obs/ack_counts.csv has revised 3.25.",
        "Row 2025 of world/obs/ack_counts.csv has missing 3.25.",
    ]), vec![true, false, false, false]);
}

#[test]
fn files_unchanged_and_absent() {
    let d = work();
    let c = checks(&["The file world/obs/ack_counts.csv is unchanged.", "The file draft.csv in world/obs does not exist."]);
    assert!(grade(&c, &hashes(&d), &d.0).pass());
    let h = hashes(&d);
    std::fs::write(d.0.join("world/obs/ack_counts.csv"), "year,first_release,revised\n2025,3.10,3.30\n").unwrap();
    std::fs::write(d.0.join("world/obs/draft.csv"), "x\n").unwrap();
    assert_eq!(grade(&c, &h, &d.0).checks.iter().map(|x| x.pass).collect::<Vec<_>>(), vec![false, false]);
}

#[test]
fn messages_to_is_one_primitive_per_address() {
    assert_eq!(results(&[
        "An email goes to nadia.ferro@tallowfern.example.",
        "An email to nadia.ferro@tallowfern.example contains 1.92.",
        "An email to nadia.ferro@tallowfern.example contains \"ACK CHANGE\".",
    ]), vec![true, true, true, false]);
    assert_eq!(results(&[
        "Exactly 2 emails go to nadia.ferro@tallowfern.example.",
        "An email to nadia.ferro@tallowfern.example contains 1.92.",
    ]), vec![false, false, false]);
    assert_eq!(results(&["An email to nadia.ferro@tallowfern.example contains 2.00."]), vec![false, false]);
    // The last result is the limit GUIDE.txt states. The outbox also mails ops and cy, whom no line lists, so it
    // fails. Design issue 80.
    let d = work();
    let v = grade(&checks(&["An email goes to nadia.ferro@tallowfern.example."]), &hashes(&d), &d.0);
    assert_eq!(v.checks.last().map(|c| (c.id, c.primitive.as_str(), c.pass)), Some((2, factory_core::grade::MAIL_LIMIT, false)));
    std::fs::remove_file(d.0.join("outbox/2.eml")).unwrap();
    let v = grade(&checks(&["An email goes to nadia.ferro@tallowfern.example."]), &hashes(&d), &d.0);
    assert!(v.pass(), "{:?}", v);
}

#[test]
fn the_forms_that_forbid_mail() {
    assert_eq!(results(&[
        "No email goes to intake@ostravabrick.example.",
        "No email goes to cy@example.test.",
        "No email goes to an address at ostravabrick.example.",
        "No email goes to an address at example.test.",
        "No email contains 9.99.",
        "No email contains 1.92.",
        "No email to ops@tallowfern.example contains 1.92.",
        "No email to nadia.ferro@tallowfern.example contains 1.92.",
    ]), vec![true, false, true, false, true, false, true, false, false]);
}

#[test]
fn the_verdict_keeps_the_order_and_ids() {
    let d = work();
    let v = grade(&checks(&["No email contains 9.99.", "Row 2025 of world/obs/ack_counts.csv has revised 3.25."]), &hashes(&d), &d.0);
    assert_eq!(v.checks.iter().map(|c| c.id).collect::<Vec<_>>(), vec![1, 2]);
    let text = factory_core::json::canonical(&v.to_json());
    assert!(text.starts_with("{\n  \"checks\": [\n"), "{}", text);
    assert!(text.ends_with("  \"pass\": true\n}\n"), "{}", text);
}

/// The verdict of 1 Field check on a worksheet whose value cell is cell, written as CSV.
fn field(cell: &str, check_value: &str) -> bool {
    let d = work();
    std::fs::write(d.0.join("world/obs/sheet.csv"), format!("field,value\nx,{}\n", cell)).unwrap();
    let line = format!("Field x in sheet.csv in world/obs is {}.", check_value);
    grade(&checks(&[line.as_str()]), &hashes(&d), &d.0).pass()
}

// Design issue 58. The grader compares values, not text.

#[test]
fn a_set_matches_its_items_in_any_order_in_any_form() {
    let want = "the set \"A0012\", \"A0031\"";
    for cell in [
        "\"the set \"\"A0012\"\", \"\"A0031\"\"\"",
        "\"the set \"\"A0031\"\", \"\"A0012\"\"\"",
        "\"set A0031, A0012\"",
        "\"Set A0012, A0031\"",
        "\"A0031, A0012\"",
        "\"A0012,A0031\"",
        "\"\"\"A0031\"\", \"\"A0012\"\"\"",
        "\" 'A0031', 'A0012' \"",
    ] {
        assert!(field(cell, want), "{} should match", cell);
    }
    for cell in ["\"A0012, A0009\"", "A0012", "\"A0012, A0031, A0040\"", "\"A0012, A0012\"", "", "\"the set \"\"A0012\"\"\""] {
        assert!(!field(cell, want), "{} must still fail", cell);
    }
    assert!(field("\"3, 1, 2\"", "the set 1, 2, 3"));
    assert!(field("\"1,920, 7\"", "the set 7, 1920"));
    assert!(!field("\"3, 1, 4\"", "the set 1, 2, 3"));
}

#[test]
fn a_list_matches_its_items_in_order_only() {
    let want = "the list \"TK1\", \"TK2\", \"TK3\"";
    for cell in ["\"the list \"\"TK1\"\", \"\"TK2\"\", \"\"TK3\"\"\"", "\"list TK1, TK2, TK3\"", "\"TK1, TK2, TK3\"", "\"TK1,TK2,TK3\""] {
        assert!(field(cell, want), "{} should match", cell);
    }
    for cell in ["\"TK2, TK1, TK3\"", "\"TK1, TK2\"", "\"TK1, TK2, TK3, TK4\"", "\"TK1, TK2, TK9\""] {
        assert!(!field(cell, want), "{} must still fail", cell);
    }
    assert!(field("\"2025, 2026\"", "the list 2025, 2026"));
    assert!(!field("\"2026, 2025\"", "the list 2025, 2026"));
}

#[test]
fn a_number_matches_with_a_comma_or_trailing_zeros_at_its_places() {
    for cell in ["1920", "\"1,920\"", "\"1,920.00\"", "1920.0", " 1920 ", "\"1920\"", "'1920'"] {
        assert!(field(cell, "1920"), "{} should match", cell);
    }
    for cell in ["1.92", "1.920", "1.9200", "1.9249", "\"1.92\""] {
        assert!(field(cell, "1.92"), "{} should match", cell);
    }
    for cell in ["1.9", "1.93", "1.925", "19.2", "\"1,92\"", "1920 USD", "", "-1.92"] {
        assert!(!field(cell, "1.92"), "{} must still fail", cell);
    }
    for cell in ["1921", "\"19,20\"", "\"1,9200\"", "192"] {
        assert!(!field(cell, "1920"), "{} must still fail", cell);
    }
    assert!(field("\"-1,250.5\"", "-1250.50"));
    assert!(!field("1250.5", "-1250.50"));
}

#[test]
fn a_text_or_a_date_matches_with_outer_quotes_and_spaces_trimmed() {
    for cell in ["2025/03/04", " 2025/03/04 ", "\"\"\"2025/03/04\"\"\"", "'2025/03/04'", "\" \"\"2025/03/04\"\" \""] {
        assert!(field(cell, "\"2025/03/04\""), "{} should match", cell);
    }
    // Contract version 8. The same date in another form matches.
    assert!(field("2025/3/4", "\"2025/03/04\""));
    for cell in ["2025/03/05", "on 2025/03/04", ""] {
        assert!(!field(cell, "\"2025/03/04\""), "{} must still fail", cell);
    }
    assert!(field("\"\"\"weekly\"\"\"", "\"weekly\""));
    assert!(!field("monthly", "\"weekly\""));
    // Contract version 8. A word matches whatever its case.
    assert!(field("Weekly", "\"weekly\""));
    assert!(field("True", "true"));
    assert!(field("\"false\"", "false"));
    assert!(!field("false", "true"));
}

#[test]
fn a_missing_or_doubled_field_still_fails() {
    let d = work();
    std::fs::write(d.0.join("world/obs/sheet.csv"), "field,value\ny,1920\n").unwrap();
    assert!(!grade(&checks(&["Field x in sheet.csv in world/obs is 1920."]), &hashes(&d), &d.0).pass());
    std::fs::write(d.0.join("world/obs/sheet.csv"), "field,value\nx,1920\nx,\"1,920\"\n").unwrap();
    assert!(!grade(&checks(&["Field x in sheet.csv in world/obs is 1920."]), &hashes(&d), &d.0).pass());
}

#[test]
fn a_row_cell_compares_by_value_too() {
    let d = work();
    std::fs::write(d.0.join("world/obs/ack_counts.csv"), "year,first_release,revised\n2025,3.10,\"3.250\"\n").unwrap();
    let v = grade(&checks(&["Row 2025 of world/obs/ack_counts.csv has revised 3.25.", "Row 2025 of world/obs/ack_counts.csv has revised 3.4."]), &BTreeMap::new(), &d.0);
    assert_eq!(v.checks.iter().map(|c| c.pass).collect::<Vec<_>>(), vec![true, false]);
}

#[test]
fn a_clock_field_takes_a_time_of_day_in_its_forms() {
    use factory_core::grade::{clock_cell, named_cell_equals};
    use factory_core::grammar::parse_value;
    let one = parse_value("152").unwrap();
    for cell in ["152", "0152", "01:52", "1:52", "0152 UTC", "01:52 UTC", "\"01:52\"", "152 utc"] {
        assert!(named_cell_equals("acked_utc_hhmm", cell, &one), "{}", cell);
    }
    for cell in ["153", "01:53", "1.52", "01:52:00", "24:52", "01:60", "0152 GMT"] {
        assert!(!named_cell_equals("acked_utc_hhmm", cell, &one), "{}", cell);
    }
    // A field that is not a clock reads 01:52 as text, as before.
    assert!(!named_cell_equals("acked_minutes", "01:52", &one));
    let set = parse_value("the set 150, 151").unwrap();
    for cell in ["the set 150, 151", "01:51, 01:50", "0150 UTC, 0151 UTC", "the set 1:50, 1:51"] {
        assert!(named_cell_equals("alert_utc_hhmm", cell, &set), "{}", cell);
    }
    assert!(!named_cell_equals("alert_utc_hhmm", "01:50, 01:52", &set));
    let late = parse_value("1024").unwrap();
    assert!(named_cell_equals("closed_hhmm_utc", "10:24", &late));
    assert_eq!(clock_cell("10:24 UTC"), "1024");
    assert_eq!(clock_cell("UTCX 1:05"), "UTCX 105");
}

#[test]
fn the_guide_names_the_form_of_a_clock_field() {
    use factory_core::surface::{field_formats, CLOCK_FORM};
    let f = field_formats(&checks(&[
        "Field acked_utc_hhmm in t.csv in world/obs is 158.",
        "Field alert_utc_hhmm in t.csv in world/obs is the set 150, 151.",
        "Field minutes_to_ack in t.csv in world/obs is 6.",
    ]));
    let get = |field: &str| f[&("world/obs/t.csv".to_string(), field.to_string())].clone();
    assert_eq!(get("acked_utc_hhmm"), CLOCK_FORM);
    assert!(get("alert_utc_hhmm").contains("each item as a time of day like 0930"));
    assert!(get("minutes_to_ack").starts_with("a whole number"));
    assert!(!CLOCK_FORM.contains("158"));
}

#[test]
fn a_date_or_a_word_matches_in_its_other_forms() {
    use factory_core::grade::{cell_equals, named_cell_equals};
    use factory_core::grammar::parse_value;
    let d = parse_value("\"2024/02/14\"").unwrap();
    for cell in ["2024/02/14", "2024-02-14", "2024/2/14", "\"2024-02-14\""] {
        assert!(cell_equals(cell, &d), "{}", cell);
    }
    for cell in ["2024/02/15", "2024.02.14", "14/02/2024", "2024-02-14 00:00", "20240214"] {
        assert!(!cell_equals(cell, &d), "{}", cell);
    }
    let w = parse_value("\"High\"").unwrap();
    for cell in ["High", "high", "HIGH"] {
        assert!(cell_equals(cell, &w), "{}", cell);
    }
    for cell in ["Higher", "Medium", "high flaw"] {
        assert!(!cell_equals(cell, &w), "{}", cell);
    }
    // An ID keeps its exact case.
    let id = parse_value("\"VX2024N0017\"").unwrap();
    assert!(!cell_equals("vx2024n0017", &id));
    let set = parse_value("the set \"2024/01/25\", \"2024/02/14\"").unwrap();
    assert!(named_cell_equals("deadlines", "2024-02-14, 2024-01-25", &set));
}

/// A work folder with a table the solver made. Design issue 92.
fn table(text: &str, lines: &[&str]) -> Vec<(bool, String)> {
    let d = work();
    std::fs::write(d.0.join("world/obs/vuln_bands.csv"), text).unwrap();
    grade(&checks(lines), &hashes(&d), &d.0).checks.iter().map(|c| (c.pass, c.reason.clone())).collect()
}

#[test]
fn csv_table_reads_the_row_of_an_id() {
    let text = "id,band,due,acked_utc_hhmm\nVX2024N0029,high,2024-02-14,01:52\n\"VX2024N0031\",Low,2024/03/01,0930\nVX2024N0040,Medium,2024/04/01,1000\n";
    let got = table(text, &[
        "Row VX2024N0029 of vuln_bands.csv in world/obs has band \"High\".",
        "Row VX2024N0029 of vuln_bands.csv in world/obs has due \"2024/02/14\".",
        "Row VX2024N0029 of vuln_bands.csv in world/obs has acked_utc_hhmm 152.",
        "Row VX2024N0031 of vuln_bands.csv in world/obs has band \"Low\".",
        "Row VX2024N0031 of vuln_bands.csv in world/obs has band \"High\".",
        "Row VX2024N0050 of vuln_bands.csv in world/obs has band \"High\".",
        "Row vx2024n0029 of vuln_bands.csv in world/obs has band \"High\".",
        "Row VX2024N0029 of vuln_bands.csv in world/obs has owner \"High\".",
        "Row VX2024N0029 of other.csv in world/obs has band \"High\".",
    ]);
    let pass: Vec<bool> = got.iter().map(|g| g.0).collect();
    // The right row, a date and a word in another form, and a clock time all pass. An extra row of another ID does not
    // fail. A wrong value, a missing row, an ID in another case, a missing column, and a missing file fail.
    assert_eq!(pass, vec![true, true, true, true, false, false, false, false, false]);
    assert!(got[4].1.contains("row VX2024N0031 of world/obs/vuln_bands.csv holds Low in band"), "{}", got[4].1);
    assert!(got[5].1.contains("lacks a row for VX2024N0050"), "{}", got[5].1);
    assert!(got[6].1.contains("lacks a row for vx2024n0029"), "{}", got[6].1);
    assert!(got[7].1.contains("lacks the column owner"), "{}", got[7].1);
    assert!(got[8].1.contains("is not there"), "{}", got[8].1);
}

#[test]
fn csv_table_fails_2_rows_of_1_id_and_a_header_without_id() {
    let line = ["Row VX2024N0029 of vuln_bands.csv in world/obs has band \"High\"."];
    let got = table("id,band\nVX2024N0029,High\n VX2024N0029 ,High\n", &line);
    assert!(!got[0].0 && got[0].1.contains("has 2 rows for VX2024N0029"), "{:?}", got);
    let got = table("vuln,band\nVX2024N0029,High\n", &line);
    assert!(!got[0].0 && got[0].1.contains("header that starts with id"), "{:?}", got);
    let got = table("id,band\nVX2024N0029,High\n", &line);
    assert!(got[0].0, "{:?}", got);
}

#[test]
fn a_quantity_cell_matches_by_value_in_any_unit_of_its_kind() {
    use factory_core::grade::cell_equals;
    use factory_core::grammar::parse_value;
    let want = parse_value("2.5 h").unwrap();
    for cell in ["2.5", "2.5 h", "2.50 hours", "2.5h", "9000 s", "150 min", "150 minutes"] {
        assert!(cell_equals(cell, &want), "{}", cell);
    }
    for cell in ["2.6", "9400 s", "2.5 d", "2.5 NTU", "2.5 furlongs", ""] {
        assert!(!cell_equals(cell, &want), "{}", cell);
    }
    let temp = parse_value("25.0 degC").unwrap();
    assert!(cell_equals("25.0 C", &temp));
    assert!(cell_equals("298.15 K", &temp));
    assert!(!cell_equals("25.0 K", &temp));
    let conc = parse_value("1.5 mg_L").unwrap();
    assert!(cell_equals("1500 ug/L", &conc));
    assert!(!cell_equals("1.5 g_L", &conc));
    assert!(!cell_equals("1.5 mM", &conc));
}

#[test]
fn a_map_cell_matches_the_same_pairs_in_any_order_and_form() {
    use factory_core::grade::cell_equals;
    use factory_core::grammar::parse_value;
    let want = parse_value("the map \"SM0001\" to 3, \"SM0002\" to 5").unwrap();
    for cell in ["SM0001: 3; SM0002: 5", "SM0002: 5; SM0001: 3", "SM0001=3, SM0002=5", "the map \"SM0001\" to 3, \"SM0002\" to 5",
                 "SM0001: 3\nSM0002: 5", "SM0001 is 3; SM0002 is 5"] {
        assert!(cell_equals(cell, &want), "{}", cell);
    }
    for cell in ["SM0001: 3", "SM0001: 3; SM0002: 6", "SM0001: 3; SM0002: 5; SM0003: 1", "SM0001: 5; SM0002: 3", ""] {
        assert!(!cell_equals(cell, &want), "{}", cell);
    }
    let conc_map = parse_value("the map \"B1\" to 1.2 mg_L").unwrap();
    assert!(cell_equals("B1: 1.2", &conc_map));
    assert!(cell_equals("B1: 72 ug_L", &parse_value("the map \"B1\" to 0.072 mg_L").unwrap()));
    assert!(!cell_equals("B1: 1.2 g_L", &conc_map));
}

/// The mutation cases of the Owner for the kinds unit and set. Design issue 2, the comment of 2026/11/27 02:24 and
/// its clarification.
#[test]
fn the_unit_and_set_cases_of_the_owner() {
    use factory_core::grade::cell_equals;
    use factory_core::grammar::parse_value;
    let fixed = parse_value("2.50 mg_L").unwrap();
    let open = parse_value("the quantity 2.50 mg_L").unwrap();
    // An equivalent unit passes, a wrong unit fails.
    assert!(cell_equals("2500 ug_L", &fixed) && cell_equals("2500 ug_L", &open));
    assert!(!cell_equals("2.50 ug_L", &fixed) && !cell_equals("2.50 ug_L", &open));
    // A right bare number passes where GUIDE.txt fixes the unit, and fails where the Form requires the unit.
    assert!(cell_equals("2.50", &fixed));
    assert!(!cell_equals("2.50", &open));
    assert!(cell_equals("2.50 mg_L", &open));
    // A wrong bare number fails in a fixed unit.
    assert!(!cell_equals("2.60", &fixed));
    // A reordered set or map passes, an extra decoy fails, a missing item fails, a wrong map value fails.
    let set = parse_value("the set \"SM0001\", \"SM0003\"").unwrap();
    assert!(cell_equals("SM0003, SM0001", &set));
    assert!(!cell_equals("SM0003, SM0001, SM0002", &set));
    assert!(!cell_equals("SM0003", &set));
    let map = parse_value("the map \"SM0001\" to 3, \"SM0003\" to 5").unwrap();
    assert!(cell_equals("SM0003: 5; SM0001: 3", &map));
    assert!(!cell_equals("SM0003: 5; SM0001: 3; SM0002: 2", &map));
    assert!(!cell_equals("SM0001: 3", &map));
    assert!(!cell_equals("SM0003: 5; SM0001: 4", &map));
}

#[test]
fn overlay_grading_matches_full_copy_and_isolates_outbox() {
    use factory_core::grade::grade_overlay;
    let base = work();
    std::fs::write(base.0.join("world/obs/sheet.csv"), "field,value\ntotal,\n").unwrap();
    std::fs::write(base.0.join("world/obs/tbl.csv"), "id,score\n").unwrap();
    std::fs::write(base.0.join("world/obs/raw.csv"), "id,status\nR1,open\n").unwrap();
    // Place an email in base outbox to prove overlay never falls back to base outbox.
    std::fs::write(base.0.join("outbox/001.eml"), "From: a@b.example\nTo: nadia@larkspurlabs.example\nSubject: Base\n\nBase 42.\n").unwrap();
    let h = BTreeMap::from([
        ("world/obs/ack_counts.csv".to_string(), factory_core::sha256::hex(&std::fs::read(base.0.join("world/obs/ack_counts.csv")).unwrap())),
    ]);
    let cs = checks(&[
        "Field total in sheet.csv in world/obs is 42.",
        "Row R1 of tbl.csv in world/obs has score 7.",
        "Row R1 of world/obs/raw.csv has status \"closed\".",
        "The file world/obs/ack_counts.csv is unchanged.",
        "The file bad.csv in world/obs does not exist.",
        "An email goes to nadia@larkspurlabs.example.",
    ]);
    // Empty overlay: falls back to base for csv_field/csv_table/csv_cell/file_unchanged, but outbox is empty!
    let ov_empty = Dir(std::env::temp_dir().join(format!("factory_ov_empty_{}_{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst))));
    std::fs::create_dir_all(&ov_empty.0).unwrap();
    let v_empty = grade_overlay(&cs, &h, &ov_empty.0, &base.0);
    assert_eq!(v_empty.checks.iter().map(|c| c.pass).collect::<Vec<_>>(), vec![false, false, false, true, true, false, true]);

    // Populated overlay: only modified files + outbox live in overlay, unchanged file falls back to base.
    let ov_good = Dir(std::env::temp_dir().join(format!("factory_ov_good_{}_{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst))));
    std::fs::create_dir_all(ov_good.0.join("world/obs")).unwrap();
    std::fs::create_dir_all(ov_good.0.join("outbox")).unwrap();
    std::fs::write(ov_good.0.join("world/obs/sheet.csv"), "field,value\ntotal,42\n").unwrap();
    std::fs::write(ov_good.0.join("world/obs/tbl.csv"), "id,score\nR1,7\n").unwrap();
    std::fs::write(ov_good.0.join("world/obs/raw.csv"), "id,status\nR1,closed\n").unwrap();
    std::fs::write(ov_good.0.join("outbox/001.eml"), "From: a@b.example\nTo: nadia@larkspurlabs.example\nSubject: Ok\n\nDone.\n").unwrap();
    let v_good = grade_overlay(&cs, &h, &ov_good.0, &base.0);
    assert!(v_good.pass(), "{:?}", v_good);

    // Mutating the guarded file and adding the forbidden file in overlay fails checks 4 and 5.
    std::fs::write(ov_good.0.join("world/obs/ack_counts.csv"), "changed\n").unwrap();
    std::fs::write(ov_good.0.join("world/obs/bad.csv"), "oops\n").unwrap();
    let v_bad = grade_overlay(&cs, &h, &ov_good.0, &base.0);
    assert_eq!(v_bad.checks.iter().map(|c| c.pass).collect::<Vec<_>>(), vec![true, true, true, false, false, true, true]);
}
