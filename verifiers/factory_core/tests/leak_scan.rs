//! The leak scan of the gates Bound and Hardened. A value that is only a part of a date or a time is not a leak, and
//! the same value stated as a fact still is. Design issue 16.

use factory_core::draw::{mentions_old, states_as_fact};
use factory_core::gate::small_count;

#[test]
fn a_day_or_a_month_of_a_date_is_not_a_leak() {
    assert!(!states_as_fact("Seen 2025/01/13 and closed.", "13"));
    assert!(!states_as_fact("Due on 2024/12/13.", "13"));
    assert!(!states_as_fact("Due on 2024/12/13.", "12"));
    assert!(!states_as_fact("Window 2024/10/03.", "10"));
    assert!(!states_as_fact("The coverage of 2024/04 holds every mail.", "4"));
}

#[test]
fn an_hour_or_a_minute_of_a_time_is_not_a_leak() {
    assert!(!states_as_fact("Acked at 10:15 UTC.", "10"));
    assert!(!states_as_fact("Acked at 10:15 UTC.", "15"));
    assert!(!states_as_fact("Raised 2024/02/21 03:14:22.", "14"));
    assert!(!states_as_fact("Raised 2024/02/21 03:14:22.", "22"));
}

#[test]
fn a_value_stated_as_a_fact_is_still_a_leak() {
    assert!(states_as_fact("The follow up is 13 days past due.", "13"));
    assert!(states_as_fact("Due on 2024/12/13. It is 13 days late.", "13"));
    assert!(states_as_fact("The P1 time is 10 minutes.", "10"));
    assert!(states_as_fact("The change is 1.56 percent.", "1.56"));
    assert!(states_as_fact("13", "13"));
    assert!(states_as_fact("13/20 tickets met the target.", "13"));
}

#[test]
fn the_value_scan_of_the_contract_is_unchanged() {
    // The variation scan and the evidence keep the value scan of scripts/aqc/CONTRACT.md, so a date still counts there.
    assert!(mentions_old("Due on 2024/12/13.", "13"));
    assert!(mentions_old("Acked at 10:15 UTC.", "10"));
}

#[test]
fn a_small_count_is_not_scanned_in_the_world() {
    // Design issue 23. A whole number from 0 to 99 sits in many world files by chance.
    for v in ["0", "1", "4", "14", "99", "4.0", "14.00"] {
        assert!(small_count(v), "{}", v);
    }
    for v in ["100", "1.56", "-1.04", "13.5", "2400", "-4", "vendor"] {
        assert!(!small_count(v), "{}", v);
    }
}
