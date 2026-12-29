// hybrid_recall/rerank.rs
//
// The `rerank` function.

use super::{DrawerRow, RecallFrameTuning, rerank_with_containers};

/// Reranking engine. Pure data-in, data-out — no clocks, no randomness, no IO.
/// The output is pinned byte-for-byte by the shared conformance vectors.
///
/// When `cue_terms` is non-empty the two RRF lanes become genuinely independent:
/// L-lexical ranks drawers by distinct-cue-term-match count descending
/// (input-order tie-break); L-semantic is input order (recency). When
/// `cue_terms` is empty both lanes equal input order, so RRF reduces to a
/// single list.
pub fn rerank(drawers: &[DrawerRow], tuning: &RecallFrameTuning, cue_terms: &[String]) -> Vec<DrawerRow> {
    let none: Vec<Option<String>> = vec![None; drawers.len()];
    rerank_with_containers(drawers, &none, tuning, cue_terms)
}
