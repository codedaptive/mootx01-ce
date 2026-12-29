// reduction_composition/mmr_diversity_rerank.rs
//
// The `mmr_diversity_rerank` function.

use crate::hybrid_recall::shingle_similarity;
use crate::reduction_signals::ReductionCandidate;

/// Content-shingle MMR diversity re-rank over an already-relevance-ordered pool.
/// Relevance is the pool POSITION (1.0 at the front, decaying to 0 at the back).
/// Similarity is the 3-gram shingle Jaccard. Deterministic: ties resolve to the
/// earlier pool position. `MMR(i) = λ·relevance(i) − (1−λ)·maxSim(i, selected)`.
pub fn mmr_diversity_rerank(pool: &[ReductionCandidate], lambda: f64) -> Vec<ReductionCandidate> {
    let n = pool.len();
    if n <= 1 {
        return pool.to_vec();
    }
    // Guard NaN: f64::clamp returns NaN when the input is NaN (IEEE 754). A NaN
    // lambda propagates to every MMR score, making all scores NaN. NaN > NEG_INFINITY
    // is false, so best_idx stays -1 and `best_idx as usize` wraps to usize::MAX,
    // causing an out-of-bounds panic. Default NaN to 0.5 (equal weight between
    // relevance and diversity — the neutral MMR operating point).
    let lam = if lambda.is_nan() { 0.5 } else { lambda.clamp(0.0, 1.0) };

    // relevance(i) = (n - i) / n, strictly decreasing in (0, 1].
    let relevance: Vec<f64> = (0..n).map(|i| (n - i) as f64 / n as f64).collect();

    let mut selected: Vec<usize> = Vec::with_capacity(n);
    let mut is_selected = vec![false; n];
    let mut max_sim = vec![0.0_f64; n];

    while selected.len() < n {
        let mut best_idx: isize = -1;
        let mut best_score = f64::NEG_INFINITY;
        for i in 0..n {
            if is_selected[i] {
                continue;
            }
            let score = lam * relevance[i] - (1.0 - lam) * max_sim[i];
            // Strict `>` plus ascending scan = earliest-position tie-break.
            if score > best_score {
                best_score = score;
                best_idx = i as isize;
            }
        }
        let pick = best_idx as usize;
        is_selected[pick] = true;
        selected.push(pick);
        let pick_content = &pool[pick].content;
        for i in 0..n {
            if is_selected[i] {
                continue;
            }
            let sim = shingle_similarity(&pool[i].content, pick_content) as f64;
            if sim > max_sim[i] {
                max_sim[i] = sim;
            }
        }
    }
    selected.into_iter().map(|i| pool[i].clone()).collect()
}
