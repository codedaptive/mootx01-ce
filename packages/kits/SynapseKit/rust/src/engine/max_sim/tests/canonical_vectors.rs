// codechi:test zit
//! The §3.E canonical vectors and the determinism test.

use super::*;

// ── §3.E Canonical vector tests ───────────────────────────────────────────

/// Vector COLBERT-1 (§3.E): basic MaxSim, 2 docs, exhaustive Exact-A.
///
/// Query:  Q  = [0b00000000, 0b11110000]
/// Doc 1:  D1 = [0b00000001, 0b11100000]
/// Doc 2:  D2 = [0b11111111, 0b00001111]
///
/// Using W=256 (sim = 256 − hamming):
///   doc1: q0 → min(1,3)=1 → 255; q1 → min(5,1)=1 → 255 → score=510
///   doc2: q0 → min(8,4)=4 → 252; q1 → min(4,8)=4 → 252 → score=504
#[test]
fn colbert1_basic_max_sim() {
    let scorer = MaxSimScorer::new();

    let q = vec![e8(0b00000000), e8(0b11110000)];
    let documents = docs(vec![
        ("doc1", vec![e8(0b00000001), e8(0b11100000)]),
        ("doc2", vec![e8(0b11111111), e8(0b00001111)]),
    ]);

    let results = scorer.score(&q, &documents, 2);

    assert_eq!(results.len(), 2, "expected 2 results");
    assert_eq!(results[0].item_id, "doc1");
    assert_eq!(results[0].score,   510);
    assert_eq!(results[1].item_id, "doc2");
    assert_eq!(results[1].score,   504);

    // Cross-check against naive reference.
    let reference = naive_max_sim(&q, &documents, 2);
    assert_eq!(results, reference, "scorer must match naive reference");
}

/// Vector COLBERT-2 (§3.E): score tie broken by item_id ascending.
///
/// doc1 and doc3 both score 510; doc1 < doc3 → doc1 wins the tie.
#[test]
fn colbert2_tie_break() {
    let scorer = MaxSimScorer::new();

    let q = vec![e8(0b00000000), e8(0b11110000)];
    let documents = docs(vec![
        ("doc1", vec![e8(0b00000001), e8(0b11100000)]),
        ("doc2", vec![e8(0b11111111), e8(0b00001111)]),
        ("doc3", vec![e8(0b00000001), e8(0b11100000)]),  // same tokens as doc1
    ]);

    let results = scorer.score(&q, &documents, 2);

    assert_eq!(results.len(), 2);
    assert_eq!(results[0].item_id, "doc1");
    assert_eq!(results[0].score,   510);
    assert_eq!(results[1].item_id, "doc3");
    assert_eq!(results[1].score,   510);
    // doc2 (score=504) must not appear.
    assert!(!results.iter().any(|h| h.item_id == "doc2"));
}

/// Vector COLBERT-3 (§3.E): min-tie inside a doc is value-irrelevant.
///
/// Both doc tokens are at hamming=1 from the query token → min=1 → sim=255.
#[test]
fn colbert3_min_tie_value_irrelevant() {
    let scorer = MaxSimScorer::new();

    let q = vec![e8(0b00001111)];
    let documents = docs(vec![
        // 0b00001110: bit 0 cleared → hamming=1
        // 0b00001101: bit 1 cleared → hamming=1
        ("doc4", vec![e8(0b00001110), e8(0b00001101)]),
    ]);

    let results = scorer.score(&q, &documents, 1);

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].item_id, "doc4");
    assert_eq!(results[0].score,   255);  // 256 - 1 = 255
}

// ── Determinism tests ─────────────────────────────────────────────────────

/// Same inputs → identical output across multiple calls.
#[test]
fn determinism_repeated_calls() {
    let scorer = MaxSimScorer::new();

    let q = vec![e8(0b10101010), e8(0b01010101)];
    let documents = docs(vec![
        ("a", vec![e8(0b11110000), e8(0b00001111)]),
        ("b", vec![e8(0b10101010)]),
        ("c", vec![e8(0b00000000), e8(0b11111111), e8(0b10101010)]),
    ]);

    let r1 = scorer.score(&q, &documents, 3);
    let r2 = scorer.score(&q, &documents, 3);
    let r3 = scorer.score(&q, &documents, 3);

    assert_eq!(r1, r2);
    assert_eq!(r2, r3);
}
