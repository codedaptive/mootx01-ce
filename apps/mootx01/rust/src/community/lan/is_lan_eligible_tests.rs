// codechi:test zit
use super::*;
use crate::community::lan::LanLedgerEntry;

#[test]
fn eligibility_truth_table() {
    for (sensitivity, export_eligible, lan_eligible, expected) in [
        ("normal", true, true, true),
        ("normal", true, false, false),
        ("normal", false, true, false),
        ("normal", false, false, false),
        ("elevated", true, true, true),
        ("elevated", true, false, false),
        ("elevated", false, true, false),
        ("elevated", false, false, false),
        ("restricted", true, true, false),
        ("secret", true, true, false),
        ("Normal", true, true, false),
        ("", true, true, false),
    ] {
        let entry = LanLedgerEntry { record_id: "rec-a".into(), destination_id: "personal/capture".into(), sensitivity: sensitivity.into(), export_eligible, lan_eligible };
        assert_eq!(is_lan_eligible(&entry), expected, "{sensitivity}, export={export_eligible}, lan={lan_eligible}");
    }
}
