// mmr_rank/mmr_select.rs
//
// The `mmr_select` function.

use engram_lib::Engram;

use super::closeness::closeness;

/// Greedy MMR selection. Returns selected indices into `fingerprints`, in
/// MMR order, truncated to `k`:
///
/// - Precondition: `lambda` must be in [0, 1] (the MMR score is a convex
///   blend only on that interval); out-of-range lambda panics.
/// - `k <= 0` or empty input → empty.
/// - Complexity O(k · n): each round scans the remaining candidates and
///   folds only the just-picked row into a running max-similarity vector
///   (not recomputed against the whole selected set).
/// - Tie-break: ascending input-index scan with strict `>` keeps the
///   earliest candidate when scores are equal.
pub fn mmr_select(fingerprints: &[Engram], query: &Engram, lambda: f32, k: i64) -> Vec<usize> {
    // Lambda domain check: the MMR score is a convex blend only when
    // lambda in [0, 1]. Out-of-range lambda produces out-of-spec scores.
    assert!(
        (0.0..=1.0).contains(&lambda),
        "lambda must be in [0, 1] (got {})",
        lambda
    );
    if k <= 0 || fingerprints.is_empty() {
        return Vec::new();
    }
    let n = fingerprints.len();
    let limit = std::cmp::min(k as usize, n);

    // Relevance term per candidate — fixed across rounds.
    let relevance: Vec<f32> = fingerprints.iter().map(|f| closeness(f, query)).collect();

    // Running max similarity of each candidate to the selected set.
    let mut max_sim_to_selected = vec![0.0f32; n];
    let mut is_selected = vec![false; n];
    let mut selected: Vec<usize> = Vec::with_capacity(limit);

    while selected.len() < limit {
        let mut best_idx: isize = -1;
        let mut best_score = f32::NEG_INFINITY;
        for i in 0..n {
            if is_selected[i] {
                continue;
            }
            let score = lambda * relevance[i] - (1.0 - lambda) * max_sim_to_selected[i];
            // Strict `>` + ascending scan = input-index tie-break.
            if score > best_score {
                best_score = score;
                best_idx = i as isize;
            }
        }

        // best_idx is always valid: the loop runs only while an unselected
        // candidate remains, and any finite score exceeds the -inf seed.
        let pick = best_idx as usize;
        is_selected[pick] = true;
        selected.push(pick);

        // Fold the new pick into every remaining candidate's running max.
        let pick_fp = &fingerprints[pick];
        for i in 0..n {
            if is_selected[i] {
                continue;
            }
            let sim = closeness(&fingerprints[i], pick_fp);
            if sim > max_sim_to_selected[i] {
                max_sim_to_selected[i] = sim;
            }
        }
    }

    selected
}
