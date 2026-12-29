// codechi:test rit
use super::*;
use substrate_ml::temporal_causality_fold::TemporalCausalityFold;
use substrate_types::hlc::HLC;
use super::support::{coord, entry};

// CK-PR-1 (Rust): recipe output equals the direct lens call on the same
// shaped fold output.
#[test]
fn ck_pr1_matches_direct_lens_call() {
    // Two entries: room=lab → room=study, both in the same lag bucket.
    let hlc1 = HLC::new(1000, 0, 0);
    let hlc2 = HLC::new(1001, 0, 0);
    let entries = vec![
        entry(hlc1, vec![coord("room", "string:lab")]),
        entry(hlc2, vec![coord("room", "string:study")]),
    ];
    let target = coord("room", "string:study");

    let fold = TemporalCausalityFold::fold(&entries, 128, HLC::ZERO);
    let expected = precedence(&fold.deltas, &target, 3);

    let out = run_precedence(&entries, &target, 3, 128);

    assert_eq!(out.antecedents, expected,
        "run_precedence must equal the direct lens call on fold output");
    assert_eq!(out.entry_count, 2);
}

// CK-PR-2 (Rust): empty entries → empty antecedent list and zero entries (B-8).
#[test]
fn ck_pr2_empty_entries_is_guarded() {
    let target = coord("room", "string:study");
    let out = run_precedence(&[], &target, 5, 128);
    assert!(out.antecedents.is_empty());
    assert_eq!(out.entry_count, 0);
}

// CK-PR-3 (Rust): k = 0 → empty antecedent list (B-8).
#[test]
fn ck_pr3_k_zero_is_guarded() {
    let hlc = HLC::new(1000, 0, 0);
    let entries = vec![entry(hlc, vec![coord("room", "string:lab")])];
    let target = coord("room", "string:study");
    let out = run_precedence(&entries, &target, 0, 128);
    assert!(out.antecedents.is_empty());
}
