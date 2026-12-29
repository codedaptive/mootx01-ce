// codechi:test rit
// G8: the receiver's source snapshot admits exactly A16 for facts and exactly
// Cluster A for lattice suggestions.

use std::collections::BTreeSet;

use genius_locus_kit::derivations::DerivationDisposition;
use persistence_kit::TypedValue;

use crate::p14_derivation_sync_support::*;

use super::support::{admitted_raws, assert_declared_set, sweep_outcomes};

/// G8: B holds the source drawer with state raw `raw` before the first result
/// arrives. The receiver's source `snapshot` (derivation_receiver/snapshot.rs) reads
/// that raw, and the outcome is the accept's.
fn source_outcome_for_state(raw: i64) -> Result<DerivationDisposition, String> {
    let (mut a, mut b, source_id, result_id, policies) = produced();
    let mut sequence = 0;
    send(&mut a, &mut b, "drawers", &mut sequence);
    send(&mut a, &mut b, "nodes", &mut sequence);
    let mut source = rows(&b, "drawers").into_iter().find(|row|
        row.get("id") == Some(&TypedValue::Text(source_id.clone()))).unwrap();
    let prior = match source.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(n) | TypedValue::Int(n)) => *n,
        other => panic!("missing adjective bitmap: {other:?}"),
    };
    source.values.insert("adjectiveBitmap".into(), TypedValue::Bitmap((prior & !63) | raw));
    b.storage.row_store().upsert("drawers", source.values, &["id".into()]).unwrap();
    for table in ["derivation_results", "derivation_result_parts", "kg_facts",
        "fact_derivation_bindings", "kg_fact_canonical_values"] {
        send(&mut a, &mut b, table, &mut sequence);
    }
    b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies, NOW)
        .map_err(|error| error.to_string())
}

/// G8 control: a Cluster A source drawer (raw 0) is eligible, so its result is
/// accepted. Proves the source-state fixture reaches the snapshot.
#[test]
fn g8_control_cluster_a_source_is_accepted() {
    assert_eq!(source_outcome_for_state(0), Ok(DerivationDisposition::Accepted),
        "control: a Cluster A source drawer must let its result be accepted");
}

/// G8: the receiver's source snapshot is eligible exactly for A16 = Cluster A plus
/// superseded (16), with the existing sensitivity-tier and tombstone checks.
#[test]
// slow: all 64 declared states need isolated peers to prove receiver source-snapshot admission exactly.
fn g8_receiver_source_snapshot_admits_exactly_a16() {
    let outcomes = sweep_outcomes(source_outcome_for_state);
    assert_declared_set("G8 receiver source snapshot", &outcomes,
        &admitted_raws(&outcomes, |disposition| *disposition == DerivationDisposition::Accepted),
        &BTreeSet::from([0, 1, 2, 3, 16]));
}

/// G8 lattice: the receiver snapshot question for a lattice source. The lattice
/// task's snapshot is `LatticeSuggestionAdapter.eligible`, which admits Cluster A
/// only; superseded (16) is not lattice-eligible. Writes state raw `raw` into the
/// source drawer, then accepts the lattice result through the receiver.
fn source_outcome_for_lattice_state(raw: i64) -> Result<DerivationDisposition, String> {
    let (mut a, mut b, source_id, result_id, policies) = produced_kind("lattice", None);
    let mut sequence = 0;
    send(&mut a, &mut b, "drawers", &mut sequence);
    send(&mut a, &mut b, "nodes", &mut sequence);
    let mut source = rows(&b, "drawers").into_iter().find(|row|
        row.get("id") == Some(&TypedValue::Text(source_id.clone()))).unwrap();
    let prior = match source.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(n) | TypedValue::Int(n)) => *n,
        other => panic!("missing adjective bitmap: {other:?}"),
    };
    source.values.insert("adjectiveBitmap".into(), TypedValue::Bitmap((prior & !63) | raw));
    b.storage.row_store().upsert("drawers", source.values, &["id".into()]).unwrap();
    for table in ["derivation_result_parts", "derivation_results"] {
        send(&mut a, &mut b, table, &mut sequence);
    }
    b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &policies, NOW)
        .map_err(|error| error.to_string())
}

/// G8 lattice control: a Cluster A lattice source (raw 0) is accepted, which
/// proves the lattice fixture reaches the receiver snapshot.
#[test]
fn g8_lattice_control_cluster_a_source_is_accepted() {
    assert_eq!(source_outcome_for_lattice_state(0), Ok(DerivationDisposition::Accepted),
        "control: a Cluster A lattice source must let its result be accepted");
}

/// G8 lattice: the receiver admits a lattice source exactly for Cluster A. A raw
/// outside Cluster A is refused at the eligibility check, which runs before the
/// revision check. A Cluster A raw that differs from the revision the result was
/// produced against (1..3) is stale, not refused, so the admitted predicate is
/// "not refused".
#[test]
// slow: all 64 declared states need isolated peers to prove the lattice receiver source-snapshot admission set.
fn g8_lattice_receiver_source_snapshot_admits_exactly_cluster_a() {
    let outcomes = sweep_outcomes(source_outcome_for_lattice_state);
    assert_declared_set("G8 lattice receiver source snapshot", &outcomes,
        &admitted_raws(&outcomes, |disposition| *disposition != DerivationDisposition::Refused),
        &BTreeSet::from([0, 1, 2, 3]));
}
