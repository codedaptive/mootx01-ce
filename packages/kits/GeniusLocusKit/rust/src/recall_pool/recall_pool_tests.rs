// codechi:test rit
// Tests of the pool admission: every proposal kept below the ceiling, the deterministic drop above it.

use super::*;
use crate::recall_plan::RECALL_POOL_CEILING;

fn ids(prefix: &str, n: usize) -> Vec<String> {
    (0..n).map(|i| format!("{prefix}-{i:05}")).collect()
}

fn scored(prefix: &str, n: usize) -> Vec<(String, f32)> {
    (0..n).map(|i| (format!("{prefix}-{i:05}"), 1.0 - i as f32 / (n as f32 + 1.0))).collect()
}

/// The pool keeps every proposal, past any presentation cap: 64 locus +
/// 512 graph + 64 bm25 + 64 hamming + 128 dense = 832 distinct, all admitted.
#[test]
fn a_pool_larger_than_330_keeps_every_proposal() {
    let admission = admit_recall_pool(
        &ids("locus", 64),
        &ids("graph", 512),
        &scored("bm25", 64),
        &scored("hamming", 64),
        &scored("dense", 128),
        RECALL_POOL_CEILING,
    );
    assert_eq!(admission.proposed, 832);
    assert_eq!(admission.admitted_count(), 832);
    assert!(admission.dropped.is_empty());
    assert!(admission.log_line().is_none());
    assert!(admission.admits("graph-00511") && admission.admits("dense-00127"));
}

/// Ids proposed by several lanes occupy one slot.
#[test]
fn shared_ids_take_one_slot() {
    let shared = scored("x", 10);
    let admission = admit_recall_pool(&ids("x", 10), &ids("x", 10), &shared, &shared, &shared, 10);
    assert_eq!(admission.proposed, 10);
    assert!(admission.dropped.is_empty());
}

/// Conformance vector: ceiling 5 over locus [L1, L0], graph [G0], bm25 with a tie and an
/// unsorted order, hamming repeating a bm25 id, dense. Walk: L1, L0, G0,
/// then bm25 by score desc / id asc: B-a (0.9), B-b (0.5), B-c (0.5) …
#[test]
fn the_drop_at_the_ceiling_is_deterministic_and_logged() {
    let locus = vec!["L1".to_string(), "L0".to_string()];
    let graph = vec!["G0".to_string()];
    let bm25 = vec![("B-c".to_string(), 0.5), ("B-a".to_string(), 0.9), ("B-b".to_string(), 0.5)];
    let hamming = vec![("H-a".to_string(), 0.7), ("B-a".to_string(), 0.99)];
    let dense = vec![("D-a".to_string(), 0.3)];
    let first = admit_recall_pool(&locus, &graph, &bm25, &hamming, &dense, 5);
    assert_eq!(first.proposed, 8);
    assert_eq!(first.dropped, vec!["B-c".to_string(), "H-a".to_string(), "D-a".to_string()]);
    for kept in ["L1", "L0", "G0", "B-a", "B-b"] {
        assert!(first.admits(kept), "{kept} must be admitted");
    }
    assert!(!first.admits("B-c"));
    assert_eq!(
        first.log_line().as_deref(),
        Some(
            "unionBest pool ceiling reached: 8 distinct proposals, ceiling 5, 3 dropped \
             (walk order locus, graph, bm25, hamming, dense; first dropped B-c)"
        )
    );
    // Deterministic: a different input order within the score lanes
    // yields the same admission.
    let bm25_shuffled = vec![("B-b".to_string(), 0.5), ("B-c".to_string(), 0.5), ("B-a".to_string(), 0.9)];
    let second = admit_recall_pool(&locus, &graph, &bm25_shuffled, &hamming, &dense, 5);
    assert_eq!(first, second);
}

/// At the real ceiling: 65,536 + 100 distinct proposals drop exactly the
/// last 100 in walk order.
#[test]
fn the_real_ceiling_drops_only_the_excess() {
    let bm25 = scored("bm25", RECALL_POOL_CEILING + 100);
    let admission = admit_recall_pool(&[], &[], &bm25, &[], &[], RECALL_POOL_CEILING);
    assert_eq!(admission.proposed, RECALL_POOL_CEILING + 100);
    assert_eq!(admission.admitted_count(), RECALL_POOL_CEILING);
    assert_eq!(admission.dropped.len(), 100);
    assert_eq!(admission.dropped.first().map(String::as_str), Some("bm25-65536"));
    assert_eq!(admission.dropped.last().map(String::as_str), Some("bm25-65635"));
    assert!(admission.log_line().is_some());
}
