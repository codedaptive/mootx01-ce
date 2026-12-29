// benchmark_scoring/score.rs
//
// The `score` function.

use std::collections::BTreeSet;

use super::BenchmarkScore;

/// Score a benchmark from its recall results.
///
/// - `expected_ids`: origin concept ids, in corpus order. MRR pairs
///   expected concept `i` with query `i`.
/// - `found_per_query`: recalled id lists, one per query, index-aligned;
///   each inner list is in the branch's ranked order.
///
/// Metrics (every denominator guarded; empty ⇒ 0):
/// - `recall_overlap`   = |expected ∩ foundUnion| / |expected ∪ foundUnion|
/// - `recall_precision` = |expected ∩ foundUnion| / |foundUnion|
/// - `mean_reciprocal_rank` = mean over paired concepts of 1/rank, rank =
///   1-based first position of `expected_ids[i]` in `found_per_query[i]`
///   (0 when absent); only indices `i < expected_ids.len()` are paired.
/// - `not_found_in_branch` = expected − foundUnion (C-13 signal),
///   `new_in_branch` = foundUnion − expected; both sorted.
///
/// `foundUnion` is the union across ALL queries (C-13: recalled if ANY
/// query surfaced it).
pub fn score(expected_ids: &[String], found_per_query: &[Vec<String>]) -> BenchmarkScore {
    let expected_set: BTreeSet<&String> = expected_ids.iter().collect();

    let mut found_union: BTreeSet<String> = BTreeSet::new();
    let mut reciprocal_ranks: Vec<f32> = Vec::new();
    for (index, ids) in found_per_query.iter().enumerate() {
        for id in ids {
            found_union.insert(id.clone());
        }
        // MRR pairing: query `index` scores expected concept `index`.
        if index < expected_ids.len() {
            let expected_id = &expected_ids[index];
            if let Some(pos) = ids.iter().position(|x| x == expected_id) {
                reciprocal_ranks.push(1.0 / (pos as f32 + 1.0));
            } else {
                reciprocal_ranks.push(0.0);
            }
        }
    }

    // Set differences over the union (sorted via BTreeSet iteration order).
    let not_found_in_branch: Vec<String> = expected_set
        .iter()
        .filter(|id| !found_union.contains(**id))
        .map(|id| (*id).clone())
        .collect();
    let new_in_branch: Vec<String> = found_union
        .iter()
        .filter(|id| !expected_set.contains(*id))
        .cloned()
        .collect();

    let intersection_count = expected_set
        .iter()
        .filter(|id| found_union.contains(**id))
        .count();
    // |expected ∪ foundUnion|.
    let mut union_set: BTreeSet<&String> = expected_set.clone();
    for id in &found_union {
        union_set.insert(id);
    }
    let union_count = union_set.len();

    let recall_overlap = if union_count == 0 {
        0.0
    } else {
        intersection_count as f32 / union_count as f32
    };
    let recall_precision = if found_union.is_empty() {
        0.0
    } else {
        intersection_count as f32 / found_union.len() as f32
    };
    let mean_reciprocal_rank = if reciprocal_ranks.is_empty() {
        0.0
    } else {
        reciprocal_ranks.iter().sum::<f32>() / reciprocal_ranks.len() as f32
    };

    BenchmarkScore {
        query_count: found_per_query.len(),
        recall_overlap,
        recall_precision,
        mean_reciprocal_rank,
        not_found_in_branch,
        new_in_branch,
    }
}
