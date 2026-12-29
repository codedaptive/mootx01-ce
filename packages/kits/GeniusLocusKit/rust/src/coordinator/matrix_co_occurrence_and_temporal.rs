//! `EstateCoordinator::matrix_co_occurrence_and_temporal`: The co-occurrence and temporal matrix
//! columns of one candidate against the anchor's coords: `Σ O[q, c] / liveRowCount` and `Σ T[q, c,
//! lag] / liveRowCount` over every lag bucket.

use super::*;

impl EstateCoordinator {
    /// The co-occurrence and temporal matrix columns of one candidate against
    /// the anchor's coords: `Σ O[q, c] / liveRowCount` and
    /// `Σ T[q, c, lag] / liveRowCount` over every lag bucket. The count
    /// branch keeps the i64-sum then f32-division arithmetic; "decayed" sums
    /// the §8.13 exp-decayed projections in f64 and narrows once.
    pub(super) fn matrix_co_occurrence_and_temporal(
        tier: &crate::matrix::MatrixTier,
        query_coords: &[crate::matrix::MatrixValueCoord],
        candidate_coords: &[crate::matrix::MatrixValueCoord],
        use_decayed: bool,
    ) -> (f32, f32) {
        let live = tier.live_row_count;
        if use_decayed {
            let mut co_sum: f64 = 0.0;
            let mut t_sum: f64 = 0.0;
            for q in query_coords {
                for c in candidate_coords {
                    let key = crate::matrix::MatrixCoOccurKey::new(q.clone(), c.clone());
                    co_sum += tier.co_occurrence_decayed.get(&key).copied().unwrap_or(0.0);
                }
            }
            for q in query_coords {
                for c in candidate_coords {
                    for &lag in crate::matrix::MatrixTier::LAG_BUCKETS {
                        let key = crate::matrix::MatrixTemporalKey { source: q.clone(), target: c.clone(), lag_bucket: lag };
                        t_sum += tier.temporal_causality_decayed.get(&key).copied().unwrap_or(0.0);
                    }
                }
            }
            ((co_sum / live as f64) as f32, (t_sum / live as f64) as f32)
        } else {
            let mut co_sum: i64 = 0;
            let mut t_sum: i64 = 0;
            for q in query_coords {
                for c in candidate_coords {
                    let key = crate::matrix::MatrixCoOccurKey::new(q.clone(), c.clone());
                    co_sum += tier.co_occurrence.get(&key).copied().unwrap_or(0);
                }
            }
            for q in query_coords {
                for c in candidate_coords {
                    for &lag in crate::matrix::MatrixTier::LAG_BUCKETS {
                        let key = crate::matrix::MatrixTemporalKey { source: q.clone(), target: c.clone(), lag_bucket: lag };
                        t_sum += tier.temporal_causality.get(&key).copied().unwrap_or(0);
                    }
                }
            }
            (co_sum as f32 / live as f32, t_sum as f32 / live as f32)
        }
    }
}
