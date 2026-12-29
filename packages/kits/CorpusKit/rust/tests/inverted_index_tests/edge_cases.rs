// codechi:test zut
// Past 150 lines: nine short InvertedIndex edge cases (k bounds, empty and unknown queries, tie-break, rounding, BM25 routing), one table of boundaries.
use super::*;

#[test]
fn zero_score_hits_are_not_returned() {
    let index = make_index(vec![(0, vec![
        ("aardvark", 0), ("alpha", 300), ("bravo", 100), ("excluded", 200),
    ])], 4);
    let query = bm25_query(&[0]);
    let rows = [
        ("wand", index.top_k(&query, 10, Algorithm::Wand), &["alpha", "excluded", "bravo"][..]),
        ("block_max_wand", index.top_k(&query, 10, Algorithm::BlockMaxWand), &["alpha", "excluded", "bravo"][..]),
        ("exhaustive_scan", index.exhaustive_scan(&query, 10), &["alpha", "excluded", "bravo"][..]),
        ("scoped_top_k", index.scoped_top_k(&query, 10, &|id| id != "excluded"), &["alpha", "bravo"][..]),
    ];
    let mut failures = Vec::new();
    for (name, hits, expected) in rows {
        let ids: Vec<_> = hits.iter().map(|hit| hit.item_id.as_str()).collect();
        if ids != expected { failures.push(format!("{name}: expected {expected:?}, got {ids:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// MARK: — InvertedIndex edge cases

#[test]
fn top_k_at_usize_max_returns_every_hit() {
    let index = make_index(
        vec![
            (0, vec![("doc1", 200), ("doc2", 300), ("doc3", 100)]),
            (1, vec![("doc4", 400)]),
        ],
        4,
    );
    let query = bm25_query(&[0]);

    for algorithm in [Algorithm::Wand, Algorithm::BlockMaxWand] {
        let hits = index.top_k(&query, usize::MAX, algorithm);
        let ids: Vec<&str> = hits.iter().map(|hit| hit.item_id.as_str()).collect();
        assert_eq!(ids, vec!["doc2", "doc1", "doc3"]);
    }
}

#[test]
fn empty_query_returns_empty() {
    let index = make_index(vec![(0, vec![("doc1", 100)])], 1);
    assert!(index.top_k(&[], 5, Algorithm::Wand).is_empty());
    assert!(index.top_k(&[], 5, Algorithm::BlockMaxWand).is_empty());
    assert!(index.exhaustive_scan(&[], 5).is_empty());
}

#[test]
fn k_zero_returns_empty() {
    let index = make_index(vec![(0, vec![("doc1", 100)])], 1);
    assert!(index.top_k(&bm25_query(&[0]), 0, Algorithm::Wand).is_empty());
}

#[test]
fn unknown_term_returns_empty() {
    let index = make_index(vec![(0, vec![("doc1", 100)])], 1);
    assert!(index.top_k(&bm25_query(&[99]), 5, Algorithm::Wand).is_empty());
}

#[test]
fn id_tie_break_smaller_wins() {
    // Two docs with identical impact → "apple" beats "zebra".
    let index = make_index(vec![(0, vec![("apple", 100), ("zebra", 100)])], 2);
    let hits = index.top_k(&bm25_query(&[0]), 1, Algorithm::BlockMaxWand);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].item_id, "apple", "smaller item_id must win tie");
}

// MARK: — quantize_impact round-half-to-even (banker's rounding)
//
// quantize_impact(v) = round_half_even(v * QUANT_SCALE) where QUANT_SCALE = 100.
// So quantize_impact(0.025) = round_half_even(2.5) = 2  (even).
//    quantize_impact(0.035) = round_half_even(3.5) = 4  (even).
//    quantize_impact(0.005) = round_half_even(0.5) = 0  (even).

#[test]
fn quantize_round_half_to_even() {
    // 2.5 scaled-half → nearest even 2.
    assert_eq!(quantize_impact(0.025), 2,  "round-half-to-even: 2.5 → 2");
    // 3.5 scaled-half → nearest even 4.
    assert_eq!(quantize_impact(0.035), 4,  "round-half-to-even: 3.5 → 4");
    // 0.5 scaled-half → nearest even 0.
    assert_eq!(quantize_impact(0.005), 0,  "round-half-to-even: 0.5 → 0");
    // -0.5 scaled-half → nearest even 0 (magnitude rounding).
    assert_eq!(quantize_impact(-0.005), 0, "round-half-to-even: -0.5 → 0");
    // Exact integers scale cleanly.
    assert_eq!(quantize_impact(1.0), 100);
    assert_eq!(quantize_impact(0.0), 0);
    // Normal rounding (no tie): 0.024 → 2, 0.026 → 3.
    assert_eq!(quantize_impact(0.024), 2);
    assert_eq!(quantize_impact(0.026), 3);
}

// MARK: — BM25Index routing tests (refactored path)

#[test]
fn bm25_index_higher_tf_ranks_first() {
    use corpus_kit::BM25Index;
    use corpus_kit_providers::DeterministicTokenizer;
    use std::sync::Arc;
    use uuid::Uuid;

    let tok = Arc::new(DeterministicTokenizer::new());
    let mut idx = BM25Index::new(tok);
    let id1 = Uuid::new_v4();
    let id2 = Uuid::new_v4();

    idx.index_documents(vec![
        (id1, "cat cat cat cat cat"),
        (id2, "cat and one other thing"),
    ]);

    let tokens = idx.tokenize_query("cat");
    let results = idx.top_k(5, &tokens);

    assert!(!results.is_empty(), "should return results");
    assert_eq!(results[0].0, id1, "higher TF doc must rank first via engine");
}

#[test]
fn bm25_index_remove_clears_doc() {
    use corpus_kit::BM25Index;
    use corpus_kit_providers::DeterministicTokenizer;
    use std::sync::Arc;
    use uuid::Uuid;

    let tok = Arc::new(DeterministicTokenizer::new());
    let mut idx = BM25Index::new(tok);
    let id = Uuid::new_v4();

    idx.index_documents(vec![(id, "ephemeral rare term content")]);
    assert_eq!(idx.document_count(), 1);

    idx.remove(id);
    assert_eq!(idx.document_count(), 0);

    let toks = idx.tokenize_query("ephemeral");
    assert!(idx.top_k(5, &toks).is_empty(), "removed doc must not appear");
}

// MARK: — k > N: all three algorithms agree and return N results

/// k>N: WAND == BMW == exhaustive when k much larger than corpus.
/// Requesting k=1000 results from a 3-doc corpus must return exactly 3
/// results and all algorithms must agree on ordering.
#[test]
fn k_larger_than_corpus_returns_all_docs_and_algorithms_agree() {
    let index = make_index(
        vec![
            (0, vec![("alpha", 300), ("beta", 200), ("gamma", 100)]),
            (1, vec![("alpha", 150), ("gamma", 250)]),
        ],
        3, // numDocs
    );
    let query = bm25_query(&[0, 1]);
    let k: usize = 1000;

    let wand_hits = index.top_k(&query, k, Algorithm::Wand);
    let bmw_hits  = index.top_k(&query, k, Algorithm::BlockMaxWand);
    let scan_hits = index.exhaustive_scan(&query, k);

    // All three must return exactly 3 docs (corpus size), not 1000.
    assert_eq!(wand_hits.len(), 3, "WAND k=1000 on 3-doc corpus must return 3");
    assert_eq!(bmw_hits.len(),  3, "BMW k=1000 on 3-doc corpus must return 3");
    assert_eq!(scan_hits.len(), 3, "Exhaustive k=1000 on 3-doc corpus must return 3");

    // All three must agree on the ordered item list.
    let wand_ids: Vec<&str> = wand_hits.iter().map(|h| h.item_id.as_str()).collect();
    let bmw_ids:  Vec<&str> = bmw_hits.iter().map(|h| h.item_id.as_str()).collect();
    let scan_ids: Vec<&str> = scan_hits.iter().map(|h| h.item_id.as_str()).collect();
    assert_eq!(wand_ids, bmw_ids,  "WAND and BMW must produce identical ordered item IDs for k>N");
    assert_eq!(wand_ids, scan_ids, "WAND and exhaustive must produce identical ordered item IDs for k>N");

    // Scores must match within float rounding tolerance.
    for i in 0..3 {
        assert!(
            (wand_hits[i].impact - scan_hits[i].impact).abs() < 0.01,
            "Score mismatch at rank {} for k>N: WAND={} exhaustive={}",
            i, wand_hits[i].impact, scan_hits[i].impact
        );
    }
}
