// codechi:test rit
// brain/conflict_projection_pass/conflict_projection_pass_tests.rs — the
// projection and coordinate-index tests.
// Over 150 lines: the projection and coordinate-index tests; the conversion splits a test file only past 300 lines.
//
// The hardcoded key, transaction-time and stable-id literals are a cross-port
// conformance fixture and must not change. Ledger case F16 lives here per
// SUBSTRATEML_SPEC § 5.29.
use locus_kit::kg_fact::KGFact;
use std::collections::HashMap;
use substrate_ml::conflict_projection::{ConflictRuleRegistry, TemporalBasis};

use super::*;
use substrate_ml::conflict_projection::{evaluate, ConflictOutcomeKind};

fn fact(
    id: &str,
    subject: &str,
    predicate: &str,
    object: &str,
    source: &str,
    adjective_bitmap: i64,
) -> KGFact {
    let mut f = KGFact::new(
        id.into(),
        subject.into(),
        predicate.into(),
        object.into(),
        source.into(),
        // Epoch milliseconds (the LocusKit Rust clock).
        1_700_000_000_000,
    );
    f.adjective_bitmap = adjective_bitmap;
    f
}

fn default_fact() -> KGFact {
    fact("fact-1", "Sarah Chen C0", "Employer", "Acme Robotics", "drawer-a", 0)
}

/// Golden projection literals (generated once, pinned across ports).
#[test]
fn golden_projection() {
    let mut times = HashMap::new();
    times.insert("drawer-a".to_string(), 1_690_000_000_i64);
    let result = project(&[default_fact()], &times, &ConflictRuleRegistry::v01());
    assert_eq!(result.diagnostics.scanned, 1);
    assert_eq!(result.diagnostics.projected, 1);
    let s = &result.signatures[0];
    assert_eq!(s.key, "person:sarah chen c0");
    assert_eq!(s.dimension, "employer");
    assert_eq!(s.transaction_time, 1_700_000_000);
    assert_eq!(s.validity, TemporalBasis::Point { epoch_seconds: 1_690_000_000 });
    assert_eq!(s.evidence_locator.as_deref(), Some("kgfact:fact-1"));
    assert_eq!(
        s.stable_id(),
        "714b2f821567fb1a93f23e6f03e205538a4c490306d64d142811f3e53ddbc018"
    );
}

/// Exclusions are counted, never silently dropped.
#[test]
fn exclusions_are_counted() {
    let facts = vec![
        fact("f-active", "Sarah Chen C0", "Employer", "Acme Robotics", "drawer-a", 0),
        // State bits 0–5: withdrawn = 18.
        fact("f-withdrawn", "Sarah Chen C0", "Employer", "Acme Robotics", "drawer-a", 18),
        fact("f-unregistered", "Sarah Chen C0", "favorite color", "red", "drawer-a", 0),
        // Registered dimension, object outside the closed enum set.
        fact("f-unparsed", "Sarah Chen C0", "Employer", "Globex Corp", "drawer-a", 0),
    ];
    let result = project(&facts, &HashMap::new(), &ConflictRuleRegistry::v01());
    assert_eq!(result.diagnostics.scanned, 4);
    assert_eq!(result.diagnostics.projected, 1);
    assert_eq!(result.diagnostics.inactive, 1);
    assert_eq!(result.diagnostics.unregistered, 1);
    assert_eq!(result.diagnostics.unparsed, 1);
    // No event time supplied → unknown validity (M0 §5), still projects.
    assert_eq!(result.signatures[0].validity, TemporalBasis::Unknown);
}

/// Predicate spelling folds through dimension_key.
#[test]
fn predicate_spelling_folds() {
    let f = fact("f1", "Sarah Chen C0", "  Primary   Language ", "Rust", "d1", 0);
    let result = project(&[f], &HashMap::new(), &ConflictRuleRegistry::v01());
    assert_eq!(result.diagnostics.projected, 1);
    assert_eq!(result.signatures[0].rule_id, "dim.person.primary_language");
}

/// Index pairs only within a coordinate, never same-drawer pairs.
#[test]
fn index_pairs_within_coordinate_only() {
    let facts = vec![
        fact("f1", "Sarah Chen C0", "Employer", "Acme Robotics", "d1", 0),
        fact("f2", "Sarah Chen C0", "Employer", "Beta Corp", "d2", 0),
        // Same coordinate, same drawer as f1 — must not pair with f1.
        fact("f3", "Sarah Chen C0", "Employer", "Halcyon Labs", "d1", 0),
        // Different subject — different bucket, no pairs.
        fact("f4", "Noor Haddad C1", "Employer", "Vireo Systems", "d3", 0),
    ];
    let result = project(&facts, &HashMap::new(), &ConflictRuleRegistry::v01());
    let mut index = ConflictCoordinateIndex::default();
    index.insert_all(result.signatures);
    let pairs = index.pairs();
    // f1–f2, f2–f3 (f1–f3 same drawer, f4 alone in its bucket).
    assert_eq!(pairs.len(), 2);
    assert_eq!(index.truncated_buckets(), 0);
    for (a, b) in &pairs {
        assert_ne!(a.source_drawer_id, b.source_drawer_id);
        assert_eq!(
            ConflictCoordinateIndex::bucket_key(a),
            ConflictCoordinateIndex::bucket_key(b)
        );
    }
}

/// F16 — an oversized bucket keeps its first `bucket_cap` signatures
/// and reports the truncation.
#[test]
fn f16_oversized_bucket_truncates() {
    let facts = vec![
        fact("f1", "Sarah Chen C0", "Employer", "Acme Robotics", "d1", 0),
        fact("f2", "Sarah Chen C0", "Employer", "Beta Corp", "d2", 0),
        fact("f3", "Sarah Chen C0", "Employer", "Halcyon Labs", "d3", 0),
    ];
    let result = project(&facts, &HashMap::new(), &ConflictRuleRegistry::v01());
    let mut index = ConflictCoordinateIndex::new(2);
    index.insert_all(result.signatures);
    assert_eq!(index.truncated_buckets(), 1);
    assert_eq!(index.truncated_bucket_keys(), ["person:sarah chen c0|employer"]);
    // First two kept in insertion order → exactly one pair.
    let pairs = index.pairs();
    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0].0.source_drawer_id, "d1");
    assert_eq!(pairs[0].1.source_drawer_id, "d2");
}

/// The pair walk is deterministic and bucket keys walk sorted.
#[test]
fn pair_walk_is_deterministic() {
    let facts = vec![
        fact("f1", "Sarah Chen C0", "Employer", "Acme Robotics", "d1", 0),
        fact("f2", "Sarah Chen C0", "Employer", "Beta Corp", "d2", 0),
        fact("f3", "Noor Haddad C1", "Employer", "Halcyon Labs", "d3", 0),
        fact("f4", "Noor Haddad C1", "Employer", "Vireo Systems", "d4", 0),
    ];
    let result = project(&facts, &HashMap::new(), &ConflictRuleRegistry::v01());
    let mut first = ConflictCoordinateIndex::default();
    first.insert_all(result.signatures.clone());
    let mut second = ConflictCoordinateIndex::default();
    second.insert_all(result.signatures);
    let a: Vec<String> = first
        .pairs()
        .iter()
        .map(|(x, y)| format!("{}+{}", x.stable_id(), y.stable_id()))
        .collect();
    let b: Vec<String> = second
        .pairs()
        .iter()
        .map(|(x, y)| format!("{}+{}", x.stable_id(), y.stable_id()))
        .collect();
    assert_eq!(a, b);
    assert_eq!(a.len(), 2);
    // Buckets walk in sorted key order: noor before sarah.
    assert_eq!(first.pairs()[0].0.key, "person:noor haddad c1");
}

/// End-to-end through the evaluator: the pair the index yields
/// evaluates to ProvenContradiction.
#[test]
fn indexed_pair_evaluates_to_proven_contradiction() {
    let facts = vec![
        fact("f1", "Sarah Chen C0", "Employer", "Acme Robotics", "d1", 0),
        fact("f2", "Sarah Chen C0", "Employer", "Beta Corp", "d2", 0),
    ];
    let mut times = HashMap::new();
    times.insert("d1".to_string(), 500_i64);
    times.insert("d2".to_string(), 500_i64);
    let reg = ConflictRuleRegistry::v01();
    let result = project(&facts, &times, &reg);
    let mut index = ConflictCoordinateIndex::default();
    index.insert_all(result.signatures);
    let pairs = index.pairs();
    assert_eq!(pairs.len(), 1);
    let outcome = evaluate(&pairs[0].0, &pairs[0].1, &reg, false);
    assert_eq!(outcome.kind, ConflictOutcomeKind::ProvenContradiction);
}
