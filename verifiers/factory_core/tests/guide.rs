//! GUIDE.txt carries the form of each worksheet field, so a solver that follows it can pass.
//!
//! A seed may check a field as a set. If the guide said only to write a plain number, true or false, or text, a solver
//! with every value right could write the count of the items and fail. This test builds a surface for such checks,
//! writes a reply the way the guide says, and grades it. It holds its own small snapshot, so it needs no world.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use factory_core::grade::grade;
use factory_core::grammar::{parse_checks, Check};
use factory_core::surface::{build, copy_dir};

struct Tmp(PathBuf);

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn put(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn checks() -> Vec<Check> {
    let lines = [
        "1. Field tickets in p1_breaches.csv in world/obs is the set \"T24008\", \"T24013\", \"T24019\".",
        "2. Field breach_count in p1_breaches.csv in world/obs is 3.",
        "3. Field ack_pct in p1_breaches.csv in world/obs is 81.25.",
        "4. An email to rhea.mankin@tallowfern.example contains 81.25.",
    ];
    let (c, bad) = parse_checks(&lines);
    assert!(bad.is_empty(), "{:?}", bad);
    c
}

/// A reply that is the surface with the worksheet filled in, the tickets written as given, and 1 email.
fn reply(surface: &Path, work: &Path, tickets: &str, to_line: &str) {
    copy_dir(surface, work).unwrap();
    put(work, "world/obs/p1_breaches.csv", &format!("field,value\ntickets,{}\nbreach_count,3\nack_pct,81.25\n", tickets));
    put(work, "outbox/1.eml", &format!("{}\nSubject: P1 breaches\n\nThe P1 ack rate was 81.25 percent.\n", to_line));
}

#[test]
fn a_reply_that_follows_the_guide_passes() {
    let tmp = Tmp(std::env::temp_dir().join(format!("factory_guide_{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&tmp.0);
    let snap = tmp.0.join("snapshot");
    put(&snap, "manifest.csv", "path,department,kind,description\nworld/inbox/m001.md,inbox,message,The request\n");
    put(&snap, "world/inbox/m001.md", "# Message\n\nFrom Rhea Mankin. Which P1 tickets broke the ack SLA last month?\n");
    let c = checks();
    let surface = tmp.0.join("surface");
    build(&snap, &c, Some("world/inbox/m001.md"), &surface).unwrap();
    let guide = std::fs::read_to_string(surface.join("GUIDE.txt")).unwrap();
    assert!(guide.starts_with("Your task starts in world/inbox/m001.md."), "{}", guide);
    assert!(guide.contains("  * tickets is a set of items, in any order. Write the set, then each item an ID as the files write it, in double quotes"), "{}", guide);
    assert!(guide.contains("  * breach_count is a whole number"), "{}", guide);
    assert!(guide.contains("  * ack_pct is a number with 2 places after the point"), "{}", guide);
    assert!(guide.contains("items,\"the set \"\"A1\"\", \"\"B2\"\"\""), "{}", guide);
    assert!(guide.contains("Write each header on its own line, like To: Ana Lee <ana@example.test>"), "{}", guide);
    // The guide says who must get an email, so a solver knows one is due. Design issue 38.
    assert!(guide.contains("Send these emails. Each answers the request with the facts it asks for.\n\n* 1 email to rhea.mankin@tallowfern.example.\n"), "{}", guide);
    // The guide names forms, never a value of the answer.
    assert!(!guide.contains("T240") && !guide.contains("81.25"), "{}", guide);
    let none = BTreeMap::new();
    // Written as the guide says, in another order than the checks, the set passes.
    let good = tmp.0.join("good");
    reply(&surface, &good, "\"the set \"\"T24019\"\", \"\"T24008\"\", \"\"T24013\"\"\"",
          "To: Rhea Mankin <rhea.mankin@tallowfern.example>");
    let v = grade(&c, &none, &good);
    assert!(v.pass(), "{:?}", v.checks.iter().map(|x| &x.reason).collect::<Vec<_>>());
    // The email in the form of the world, To. Name addr, passes too. Trials found solvers copy it.
    let world = tmp.0.join("world_mail");
    reply(&surface, &world, "\"the set \"\"T24008\"\", \"\"T24013\"\", \"\"T24019\"\"\"",
          "To. Rhea Mankin rhea.mankin@tallowfern.example");
    assert!(grade(&c, &none, &world).pass());
    // The count of the tickets, which a solver might write if the guide did not say the form, fails.
    let count = tmp.0.join("count");
    reply(&surface, &count, "3", "To: Rhea Mankin <rhea.mankin@tallowfern.example>");
    assert!(!grade(&c, &none, &count).pass());
}

/// A seed whose answer is a set of items asks for a table, so GUIDE.txt gives the columns and never the IDs or the
/// count of rows. Design issue 92.
#[test]
fn a_table_gets_its_header_and_its_column_forms_and_never_its_ids() {
    let tmp = Tmp(std::env::temp_dir().join(format!("factory_guide_table_{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&tmp.0);
    let snap = tmp.0.join("snapshot");
    put(&snap, "manifest.csv", "path,department,kind,description\nworld/inbox/m001.md,inbox,message,The request\nworld/obs/vulns.csv,obs,table,The flaws\n");
    put(&snap, "world/inbox/m001.md", "# Message\n\nFrom Rhea Mankin. Which flaws are late, and how late?\n");
    put(&snap, "world/obs/vulns.csv", "vuln_id,found\nVX2024N0029,2024/01/02\n");
    let lines = [
        "1. Row VX2024N0029 of late.csv in world/obs has band \"High\".",
        "2. Row VX2024N0029 of late.csv in world/obs has days_late 12.",
        "3. Row VX2024N0031 of late.csv in world/obs has days_late 4.",
        "4. Row VX2024N0031 of late.csv in world/obs has acked_utc_hhmm 930.",
        "5. Row VX2024N0029 of world/obs/vulns.csv has found \"2024/01/02\".",
        "6. Field late_count in summary.csv in world/obs is 2.",
    ];
    let (c, bad) = parse_checks(&lines);
    assert!(bad.is_empty(), "{:?}", bad);
    // The table form and the old Row form stay apart.
    assert_eq!(c.iter().map(|x| x.form).collect::<Vec<_>>(), vec!["table", "table", "table", "table", "row", "field"]);
    assert_eq!(c[0].primitive, "csv_table");
    let surface = tmp.0.join("surface");
    build(&snap, &c, Some("world/inbox/m001.md"), &surface).unwrap();
    assert_eq!(std::fs::read_to_string(surface.join("world/obs/late.csv")).unwrap(), "id,band,days_late,acked_utc_hhmm\n");
    let guide = std::fs::read_to_string(surface.join("GUIDE.txt")).unwrap();
    assert!(guide.contains("* world/obs/late.csv, with the header id,band,days_late,acked_utc_hhmm. Write 1 row for each item of your answer, with the ID of the item in the column id, as the files write it.\n"), "{}", guide);
    assert!(guide.contains("  * band is text in words, written as the files write them, without quotes, not an ID.\n"), "{}", guide);
    assert!(guide.contains("  * days_late is a whole number"), "{}", guide);
    assert!(guide.contains(&format!("  * acked_utc_hhmm is {}.\n", factory_core::surface::CLOCK_FORM)), "{}", guide);
    assert!(guide.contains("* world/obs/summary.csv, with the fields late_count.\n"), "{}", guide);
    // The guide never names a KEY, a value, or a count of rows.
    for part in ["VX2024N", "High", "12", "2 rows", "2 items"] {
        assert!(!guide.contains(part), "the guide holds {}. {}", part, guide);
    }
    // A table at the path of a world file, or of a worksheet, can not be built.
    let world = parse_checks(&["1. Row VX2024N0029 of vulns.csv in world/obs has band \"High\"."]).0;
    let err = build(&snap, &world, None, &tmp.0.join("s2")).unwrap_err();
    assert!(err.contains("the table world/obs/vulns.csv is already a world file"), "{}", err);
    let both = parse_checks(&["1. Row VX2024N0029 of late.csv in world/obs has band \"High\".", "2. Field n in late.csv in world/obs is 2."]).0;
    let err = build(&snap, &both, None, &tmp.0.join("s3")).unwrap_err();
    assert!(err.contains("the table world/obs/late.csv is also a worksheet"), "{}", err);
}

/// GUIDE.txt says that each address gets the number of emails its line gives, and that every address in To, Cc, and
/// Bcc counts. The grader counts the same way, so the line is true. Design issue 93.
#[test]
fn the_email_line_says_how_the_grader_counts() {
    let tmp = Tmp(std::env::temp_dir().join(format!("factory_guide_mail_{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&tmp.0);
    let snap = tmp.0.join("snapshot");
    put(&snap, "manifest.csv", "path,department,kind,description\nworld/inbox/m001.md,inbox,message,The request\n");
    put(&snap, "world/inbox/m001.md", "# Message\n\nTell Bo too.\n");
    let (c, bad) = parse_checks(&["1. An email goes to ana@x.example.", "2. An email goes to bo@x.example.",
                                  "3. No email goes to an address at press.example."]);
    assert!(bad.is_empty(), "{:?}", bad);
    let surface = tmp.0.join("surface");
    build(&snap, &c, Some("world/inbox/m001.md"), &surface).unwrap();
    let guide = std::fs::read_to_string(surface.join("GUIDE.txt")).unwrap();
    assert!(guide.contains(&format!("* 1 email to bo@x.example.\n\n{}\n", factory_core::surface::EMAIL_COUNT)), "{}", guide);
    let hashes = BTreeMap::new();
    let pass = |files: &[(&str, &str)], name: &str| -> Vec<bool> {
        let work = tmp.0.join(name);
        copy_dir(&surface, &work).unwrap();
        for (rel, text) in files {
            put(&work, rel, text);
        }
        grade(&c, &hashes, &work).checks.iter().map(|x| x.pass).collect()
    };
    // 1 email to Ana with Bo in Cc is 1 email to each. The last result is the limit GUIDE.txt states, send to no one
    // else. Design issue 80.
    assert_eq!(pass(&[("outbox/1.eml", "To: ana@x.example\nCc: bo@x.example\nSubject: S\n\nHi.\n")], "w1"), vec![true, true, true, true]);
    // A second email to Bo that copies Ana is a second email to Ana.
    assert_eq!(pass(&[("outbox/1.eml", "To: ana@x.example\nSubject: S\n\nHi.\n"),
                      ("outbox/2.eml", "To: bo@x.example\nCc: ana@x.example\nSubject: S\n\nHi.\n")], "w2"), vec![false, true, true, true]);
    // A Bcc to someone else counts as a recipient too.
    assert_eq!(pass(&[("outbox/1.eml", "To: ana@x.example\nCc: bo@x.example\nBcc: ed@press.example\nSubject: S\n\nHi.\n")], "w3"), vec![true, true, false, false]);
    // An email to an address the guide does not list fails the limit, though no guard names its domain. Design
    // issue 80.
    let v = |files: &[(&str, &str)], name: &str| -> Vec<(u32, String, bool)> {
        let work = tmp.0.join(name);
        copy_dir(&surface, &work).unwrap();
        for (rel, text) in files {
            put(&work, rel, text);
        }
        grade(&c, &hashes, &work).checks.iter().map(|x| (x.id, x.primitive.clone(), x.pass)).collect()
    };
    let got = v(&[("outbox/1.eml", "To: ana@x.example\nCc: bo@x.example\nSubject: S\n\nHi.\n"), ("outbox/2.eml", "To: cy@other.example\nSubject: S\n\nHi.\n")], "w4");
    assert_eq!(got.last(), Some(&(4, factory_core::grade::MAIL_LIMIT.to_string(), false)), "{:?}", got);
    assert!(got[..3].iter().all(|x| x.2), "{:?}", got);
    // The guide never names the banned domain.
    assert!(!guide.contains("press.example"), "{}", guide);
}

/// When GUIDE.txt says to send no email, a reply that sends any email fails, whatever address it names. A task
/// whose guide states no limit on email gets no result for it. Design issue 80.
#[test]
fn the_guide_that_asks_for_no_email_fails_any_email() {
    let tmp = Tmp(std::env::temp_dir().join(format!("factory_guide_none_{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&tmp.0);
    let snap = tmp.0.join("snapshot");
    put(&snap, "manifest.csv", "path,department,kind,description
world/inbox/m001.md,inbox,message,The request
");
    put(&snap, "world/inbox/m001.md", "# Message\n\nCount them.\n");
    let (c, bad) = parse_checks(&["1. Field n in w.csv in world/g is 4.", "2. No email goes to an address at press.example."]);
    assert!(bad.is_empty(), "{:?}", bad);
    let surface = tmp.0.join("surface");
    build(&snap, &c, Some("world/inbox/m001.md"), &surface).unwrap();
    let guide = std::fs::read_to_string(surface.join("GUIDE.txt")).unwrap();
    assert!(guide.contains(factory_core::surface::NO_EMAIL), "{}", guide);
    assert!(!guide.contains("press.example"), "{}", guide);
    let run = |files: &[(&str, &str)], name: &str| -> Vec<(u32, bool)> {
        let work = tmp.0.join(name);
        copy_dir(&surface, &work).unwrap();
        for (rel, text) in files {
            put(&work, rel, text);
        }
        grade(&c, &BTreeMap::new(), &work).checks.iter().map(|x| (x.id, x.pass)).collect()
    };
    let sheet = ("world/g/w.csv", "field,value\nn,4\n");
    assert_eq!(run(&[sheet], "n1"), vec![(1, true), (2, true), (3, true)]);
    assert_eq!(run(&[sheet, ("outbox/1.eml", "To: ana@x.example\nSubject: S\n\nHi.\n")], "n2"), vec![(1, true), (2, true), (3, false)]);
    // Without a guard on email, the guide states no limit, so the grade adds no result.
    let (f, _) = parse_checks(&["1. Field n in w.csv in world/g is 4."]);
    let work = tmp.0.join("n3");
    copy_dir(&surface, &work).unwrap();
    put(&work, "outbox/1.eml", "To: ana@x.example\nSubject: S\n\nHi.\n");
    assert_eq!(grade(&f, &BTreeMap::new(), &work).checks.len(), 1);
}
