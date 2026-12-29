// hybrid_recall/rerank_with_containers.rs
//
// The `rerank_with_containers` function.

use substrate_ml::shingle_similarity as substrate_shingle;

use super::{DrawerRow, RecallFrameTuning, shingles};

/// `rerank` with each drawer's container beside it (ADR-027 D3): two
/// drawers whose containers are both `Some` and equal score 1.0 in the MMR
/// similarity before any shingle compare; a `None` container uses the
/// shingle term. `containers` is aligned with `drawers`.
pub fn rerank_with_containers(
    drawers: &[DrawerRow],
    containers: &[Option<String>],
    tuning: &RecallFrameTuning,
    cue_terms: &[String],
) -> Vec<DrawerRow> {
    debug_assert_eq!(containers.len(), drawers.len(), "containers align with drawers");
    if drawers.is_empty() {
        return Vec::new();
    }

    // Build lexical rank: sorted by distinct-cue-term-match count descending
    // with input-order as a stable tie-break. Distinct count (not occurrence
    // count) — generic terms that appear many times in one drawer award only
    // +1, preventing inflation above drawers that match more distinct terms.
    // When cue_terms is empty lexical_order == input order, collapsing both
    // lanes to the same sequence.
    let lexical_order: Vec<usize> = if cue_terms.is_empty() {
        (0..drawers.len()).collect()
    } else {
        let low_terms: Vec<String> = cue_terms.iter().map(|t| t.to_lowercase()).collect();
        // (match_count, original_index) for stable sort.
        let mut scored: Vec<(usize, usize)> = drawers
            .iter()
            .enumerate()
            .map(|(idx, d)| {
                let lower = d.content.to_lowercase();
                let distinct = low_terms.iter().filter(|t| lower.contains(t.as_str())).count();
                (distinct, idx)
            })
            .collect();
        // Sort by count DESC; input index ASC as stable tie-break.
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        scored.into_iter().map(|(_, idx)| idx).collect()
    };

    // O(1) lookup from original index to lexical rank.
    let mut lex_rank: Vec<usize> = vec![0; drawers.len()];
    for (rank, &idx) in lexical_order.iter().enumerate() {
        lex_rank[idx] = rank;
    }

    // RRF with genuinely independent lanes:
    // L-lexical: ranked by distinct-cue-term count (or input order when empty).
    // L-semantic: input order (recency — the verb's natural ordering).
    // When cue_terms is empty both lanes equal input order — the formula
    // reduces to the single-list math.
    let mut rrf_score: Vec<f32> = Vec::with_capacity(drawers.len());
    for sem_rank in 0..drawers.len() {
        let l_rank = lex_rank[sem_rank];
        let lexical = 1.0 / ((tuning.rrf_k as f32) + (l_rank as f32) + 1.0);
        let semantic = 1.0 / ((tuning.rrf_k as f32) + (sem_rank as f32) + 1.0);
        rrf_score.push(tuning.bm25_weight * lexical + tuning.vector_weight * semantic);
    }

    // Normalise RRF into [0, 1]. Fall back to 0.5 when every value is
    // equal (single-row or degenerate input).
    let max_rrf = rrf_score.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let min_rrf = rrf_score.iter().copied().fold(f32::INFINITY, f32::min);
    let range = max_rrf - min_rrf;
    let relevance = |idx: usize| -> f32 {
        if range > 0.0 {
            (rrf_score[idx] - min_rrf) / range
        } else {
            0.5
        }
    };

    let lambda = tuning.mmr_lambda;
    let mut remaining: Vec<bool> = vec![true; drawers.len()];
    let mut selected: Vec<usize> = Vec::with_capacity(drawers.len());

    // Shingle each drawer ONCE and memoize pairwise similarities. The
    // selection loop evaluates candidate-vs-selected pairs across every step
    // (~n³/6 evaluations), so per-call shingle rebuilds are too costly; with
    // cached sets and a pair memo the distinct work is at most n²/2 set
    // intersections. Output is unchanged: same substrate kernel, same values,
    // computed once.
    let shingle_sets: Vec<std::collections::BTreeSet<String>> =
        drawers.iter().map(|d| shingles(&d.content)).collect();
    let mut pair_memo: std::collections::HashMap<usize, f32> = std::collections::HashMap::new();
    let n = drawers.len();
    let mut pair_similarity = |a: usize, b: usize| -> f32 {
        let (lo, hi) = if a < b { (a, b) } else { (b, a) };
        let key = lo * n + hi;
        *pair_memo.entry(key).or_insert_with(|| {
            match (containers.get(lo), containers.get(hi)) {
                (Some(Some(a)), Some(Some(b))) if a == b => 1.0,
                _ => substrate_shingle::similarity_sets(&shingle_sets[lo], &shingle_sets[hi]),
            }
        })
    };

    while selected.len() < drawers.len() {
        let mut best_idx: isize = -1;
        let mut best_score = f32::NEG_INFINITY;
        // Iterate in stable input order so ties break deterministically.
        for (idx, alive) in remaining.iter().enumerate() {
            if !alive {
                continue;
            }
            let rel = relevance(idx);
            let max_sim = if selected.is_empty() {
                0.0
            } else {
                let mut m: f32 = 0.0;
                for &s in &selected {
                    let sim = pair_similarity(idx, s);
                    if sim > m {
                        m = sim;
                    }
                }
                m
            };
            let score = lambda * rel - (1.0 - lambda) * max_sim;
            if score > best_score {
                best_score = score;
                best_idx = idx as isize;
            }
        }
        let chosen = best_idx as usize;
        remaining[chosen] = false;
        selected.push(chosen);
    }

    selected.into_iter().map(|i| drawers[i].clone()).collect()
}
