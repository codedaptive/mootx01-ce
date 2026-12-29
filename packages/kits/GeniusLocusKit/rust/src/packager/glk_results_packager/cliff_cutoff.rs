// packager/glk_results_packager/cliff_cutoff.rs — the score-cliff row cutoff.
use super::super::PackagerThresholds;
use super::GLKResultsPackager;
use crate::recall::RecallHit;

impl GLKResultsPackager {
    /// Apply the score-cliff row cutoff algorithm.
    ///
    /// - Include the first `k_min` rows unconditionally.
    /// - Starting from index `k_min`, check each successive gap (hits[i] − hits[i+1]).
    ///   Stop when a gap ≥ c × (score[0] − score[k_max−1]) fires; cutoff = i+1 rows.
    /// - If no cliff fires, include up to `k_max` rows.
    ///
    /// Threshold is `c × max(spread, ε)` where spread = score[0] − score[k_max−1].
    pub(super) fn cliff_cutoff(&self, hits: &[RecallHit], thresholds: &PackagerThresholds) -> Vec<RecallHit> {
        let n = hits.len();
        if n == 0 {
            return vec![];
        }

        let k_min = thresholds.k_min.max(1);
        let k_max = n.min(thresholds.k_max);
        if k_min > k_max {
            return hits[..n.min(k_min.max(1))].to_vec();
        }

        // Reference spread: score[0] − score[k_max−1].
        let s0 = hits[0].score.final_score as f64;
        let s_k = hits[k_max - 1].score.final_score as f64;
        let spread = (s0 - s_k).max(1e-9);
        let cliff_threshold = thresholds.c * spread;

        let mut cutoff = k_min.min(n);

        // Walk from k_min to k_max−1. At each i, check the gap between hits[i] and
        // hits[i+1].
        for i in k_min..k_max {
            if i + 1 >= n {
                cutoff = i + 1;
                break;
            }
            let gap = hits[i].score.final_score as f64 - hits[i + 1].score.final_score as f64;
            if gap >= cliff_threshold {
                cutoff = i + 1;
                break;
            }
            cutoff = i + 1;
        }

        hits[..cutoff.min(k_max)].to_vec()
    }
}
