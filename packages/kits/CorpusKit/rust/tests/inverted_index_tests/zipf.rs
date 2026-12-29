// codechi:test zut
use super::*;

// MARK: — Zipf corpus: the logarithmic cursor on lists spanning many blocks
//
// Same seed, integer-only generator and draw order as `InvertedIndexZipfTests`
// in Tests/CorpusKitTests/InvertedIndexZipfTests.swift, so both ports build
// the same index and queries and pin the same top-k fingerprint. The cursor-level
// test and the counted cost guard live beside the private cursor in
// src/engine/inverted_index/cursor_tests.rs.

/// Failure mode: a block lookup or seek that lands one block or posting off
/// changes a bound or skips a candidate, so BMW or WAND departs from the
/// exhaustive oracle (ids, scores or tie order). Queries run on parallel threads.
#[test]
fn zipf_queries_bmw_wand_exhaustive_agree() {
    let (index, queries) = zipf_corpus();
    std::thread::scope(|s| {
        for (q, terms) in queries.iter().enumerate() {
            s.spawn(move || {
                let query = bm25_query(terms);
                for k in [10usize, 50] {
                    let scan = zipf_key(&index.exhaustive_scan(&query, k));
                    assert_eq!(scan.len(), k, "q{q} k{k} fills k");
                    assert_eq!(zipf_key(&index.top_k(&query, k, Algorithm::Wand)), scan, "WAND q{q} k{k}");
                    assert_eq!(zipf_key(&index.top_k(&query, k, Algorithm::BlockMaxWand)), scan, "BMW q{q} k{k}");
                }
            });
        }
    });
}

/// Failure mode: the two ports draw a different corpus or queries, or rank
/// them differently, and the shared fingerprint moves.
#[test]
fn zipf_exhaustive_fingerprint_matches_swift() {
    let (index, queries) = zipf_corpus();
    let lists: Vec<String> = queries
        .iter()
        .flat_map(|terms| zipf_key(&index.exhaustive_scan(&bm25_query(terms), 50)))
        .collect();
    assert_eq!(fnv1a(&lists), ZIPF_FINGERPRINT);
}
