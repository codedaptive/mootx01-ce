// fact_vectors/scoring.rs — the scoring and ranking helpers the fact reads share (module header:
// SCORING).

use locus_kit::kg_fact::KGFact;
use synapsekit::SpanVectorRow;

use crate::span_rerank::dot_query;
use super::{FactHalf, FactVectorMatch};
/// A stored row as a float probe: `u_i = f32(q_i) * scale`.
pub(super) fn dequantise(row: &SpanVectorRow) -> Vec<f32> {
    row.int8.iter().map(|q| f32::from(*q) * row.scale).collect()
}

/// `probe` against the stored `row`, or `None` when their dimensions differ.
pub(super) fn score(probe: &[f32], row: &SpanVectorRow) -> Option<f32> {
    if row.int8.len() != probe.len() {
        return None;
    }
    Some(dot_query(probe, &row.int8, row.scale))
}

/// The two halves among a fact's rows, in vector_index order.
pub(super) fn halves(rows: &[SpanVectorRow]) -> Vec<(FactHalf, &SpanVectorRow)> {
    let mut sorted: Vec<&SpanVectorRow> = rows.iter().collect();
    sorted.sort_by_key(|row| row.index);
    sorted
        .into_iter()
        .filter_map(|row| FactHalf::from_vector_index(row.index).map(|half| (half, row)))
        .collect()
}

/// Score descending, then id ascending in UTF-8 byte order.
pub(super) fn rank_order(a_score: f32, a_id: &str, b_score: f32, b_id: &str) -> std::cmp::Ordering {
    if a_score != b_score {
        // Scores are finite products of finite floats; `partial_cmp` only
        // fails on NaN, which ranks as equal and falls through to the id.
        return b_score.partial_cmp(&a_score).unwrap_or(std::cmp::Ordering::Equal);
    }
    a_id.as_bytes().cmp(b_id.as_bytes())
}

/// A `FactVectorMatch` for `fact`.
pub(super) fn vector_match(fact: &KGFact, score: f32, half: FactHalf) -> FactVectorMatch {
    FactVectorMatch {
        fact_id: fact.id.clone(),
        subject: fact.subject.clone(),
        predicate: fact.predicate.clone(),
        object: fact.object.clone(),
        source_drawer_id: fact.source_drawer_id.clone(),
        score,
        half,
    }
}

/// Score descending, fact id ascending (UTF-8 bytes), first `limit`.
pub(super) fn ranked(mut matches: Vec<FactVectorMatch>, limit: usize) -> Vec<FactVectorMatch> {
    matches.sort_by(|a, b| rank_order(a.score, &a.fact_id, b.score, &b.fact_id));
    matches.truncate(limit);
    matches
}
