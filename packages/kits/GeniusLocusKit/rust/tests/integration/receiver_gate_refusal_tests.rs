use std::sync::atomic::Ordering;
use genius_locus_kit::derivations::DerivationStore;
use super::receiver_gate_refusal_support::{Fixture, NOW};

#[test]
fn gate_refused_fact_refresh_counts_refused_and_pass_reaches_next_row() {
    let f = Fixture::new(true);
    let b = &f.receiver;
    let pass = b.coordinator.reconcile_derived_artifacts(&b.handle, 64, NOW, &f.policies);
    assert!(pass.is_ok(), "a gate refusal must not end the pass: {pass:?}");
    let pass = pass.unwrap();
    assert_eq!(pass.refused, 1);
    assert_eq!(pass.accepted, 1);
    let accepted = DerivationStore::new(b.storage.clone()).accepted(&f.refreshed.work_key).unwrap().unwrap();
    assert_eq!(accepted.result_id, f.first_id);
    let empty = b.coordinator.reconcile_derived_artifacts(&b.handle, 64, NOW + 1, &f.policies).unwrap();
    assert_eq!(empty.scanned, 0);
    let next = b.coordinator.reconcile_derived_artifacts(&b.handle, 64, NOW + 2, &f.policies).unwrap();
    assert_eq!(next.refused, 1);
}

#[test]
fn storage_failure_ends_the_pass_and_holds_the_cursor() {
    let f = Fixture::new(false);
    let b = &f.receiver;
    f.failure.store(true, Ordering::SeqCst);
    let failed = b.coordinator.reconcile_derived_artifacts(&b.handle, 64, NOW, &f.policies);
    let error = failed.expect_err("a non-gate InvalidContent must end the pass");
    assert!(error.starts_with("InvalidContent:"), "unexpected error: {error}");
    assert!(error.contains("injected acceptance closure drawers read"), "unexpected error: {error}");
    f.failure.store(false, Ordering::SeqCst);
    let retried = b.coordinator.reconcile_derived_artifacts(&b.handle, 64, NOW + 1, &f.policies).unwrap();
    assert_eq!(retried.scanned, 3);
    assert_eq!(retried.accepted, 2);
}
