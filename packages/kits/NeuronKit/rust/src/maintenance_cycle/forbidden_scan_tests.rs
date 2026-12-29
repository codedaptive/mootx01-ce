// codechi:test rit
// maintenance_cycle/forbidden_scan_tests.rs
//
// Tests that the I-3 forbidden-combination scan runs on every cycle, using
// the fakes and helpers of `maintenance_cycle::tests`.

use super::*;
use super::tests::{aged, full_scan, FakeReader, RecordingSink};

// MC-5: the I-3 forbidden-combination scan runs on every call, whatever
// the categories select. A tombstone-only cycle (decay unselected, so the
// old active row stays out) files exactly one disciplineViolation
// proposal for the forbidden drawer; a second cycle over the same scan
// files nothing new and counts it suppressed (B-4). A scan with no
// forbidden ids files no disciplineViolation proposal.
#[test]
fn mc5_forbidden_combination_scanned_on_every_call() {
    let scan = MaintenanceScan {
        forbidden_drawer_ids: vec!["d-forbidden".to_string()],
        aged_active: vec![aged("d-old", 3_000_000.0)],
        ..MaintenanceScan::default()
    };
    let reader = FakeReader { scan };
    let mut sink = RecordingSink::default();
    let mut d = MaintenanceDaemon::new(MaintenancePolicy::default());

    let first = d
        .run_cycle_scoped(1_000_000.0, &reader, &mut sink, MaintenanceCategories::TOMBSTONE)
        .expect("scoped maintenance cycle");
    let filed: Vec<(&str, &str)> = first
        .proposals_emitted
        .iter()
        .map(|f| (f.kind.as_str(), f.target.as_str()))
        .collect();
    assert_eq!(filed, vec![("disciplineViolation", "d-forbidden")]);

    let second = d
        .run_cycle_scoped(1_300_000.0, &reader, &mut sink, MaintenanceCategories::TOMBSTONE)
        .expect("scoped maintenance cycle");
    assert!(second.proposals_emitted.is_empty(), "already-proposed violation not filed again");
    assert_eq!(second.suppressed_duplicates, 1);

    let clean = FakeReader { scan: full_scan() };
    let mut clean_sink = RecordingSink::default();
    MaintenanceDaemon::new(MaintenancePolicy::default())
        .run_cycle_scoped(1_000_000.0, &clean, &mut clean_sink, MaintenanceCategories::ALL)
        .expect("scoped maintenance cycle");
    assert!(
        clean_sink.proposals.iter().all(|f| f.kind != "disciplineViolation"),
        "no forbidden ids, no discipline violation"
    );
}
