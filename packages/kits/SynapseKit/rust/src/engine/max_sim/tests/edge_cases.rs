// codechi:test zit
//! Edge cases: empty inputs, k = 0 and truncation.

use super::*;

// ── Edge case tests ───────────────────────────────────────────────────────

/// Empty query tokens → all documents score 0, ordered by item_id ASC.
#[test]
fn empty_query_tokens() {
    let scorer = MaxSimScorer::new();

    let documents = docs(vec![
        ("z", vec![e8(0b11111111)]),
        ("a", vec![e8(0b00000000)]),
        ("m", vec![e8(0b10101010)]),
    ]);

    let results = scorer.score(&[], &documents, 10);

    assert_eq!(results.len(), 3);
    for r in &results {
        assert_eq!(r.score, 0, "empty query → score 0 for {}", r.item_id);
    }
    // With all scores 0, ordering is item_id ASC: a < m < z.
    assert_eq!(results[0].item_id, "a");
    assert_eq!(results[1].item_id, "m");
    assert_eq!(results[2].item_id, "z");
}

/// Empty document token slice → document scores 0.
#[test]
fn empty_document_tokens() {
    let scorer = MaxSimScorer::new();

    let q = vec![e8(0b11110000)];
    let documents = docs(vec![
        ("empty",  vec![]),
        ("normal", vec![e8(0b11110001)]),  // hamming=1 → 255
    ]);

    let results = scorer.score(&q, &documents, 2);

    assert_eq!(results.len(), 2);
    assert_eq!(results[0].item_id, "normal");
    assert_eq!(results[0].score,   255);
    assert_eq!(results[1].item_id, "empty");
    assert_eq!(results[1].score,   0);
}

/// k=0 returns empty Vec.
#[test]
fn k_zero_returns_empty() {
    let scorer = MaxSimScorer::new();
    let documents = docs(vec![("doc", vec![e8(0)])]);
    let results = scorer.score(&[e8(0xFF)], &documents, 0);
    assert!(results.is_empty());
}

/// Empty documents BTreeMap returns empty Vec.
#[test]
fn empty_documents_returns_empty() {
    let scorer = MaxSimScorer::new();
    let documents: BTreeMap<String, Vec<Engram>> = BTreeMap::new();
    let results = scorer.score(&[e8(0xFF)], &documents, 10);
    assert!(results.is_empty());
}

/// k truncation returns min(k, documents.len()) results.
#[test]
fn k_truncation() {
    let scorer = MaxSimScorer::new();

    let q = vec![e8(0b00000000)];
    let documents = docs(vec![
        ("a", vec![e8(0b00000001)]),  // hamming=1, score=255
        ("b", vec![e8(0b00000011)]),  // hamming=2, score=254
        ("c", vec![e8(0b00000111)]),  // hamming=3, score=253
        ("d", vec![e8(0b00001111)]),  // hamming=4, score=252
    ]);

    let r2 = scorer.score(&q, &documents, 2);
    assert_eq!(r2.len(), 2);
    assert_eq!(r2[0].item_id, "a");
    assert_eq!(r2[1].item_id, "b");

    let r1 = scorer.score(&q, &documents, 1);
    assert_eq!(r1.len(), 1);
    assert_eq!(r1[0].item_id, "a");

    let r10 = scorer.score(&q, &documents, 10);
    assert_eq!(r10.len(), 4);  // only 4 docs
}
