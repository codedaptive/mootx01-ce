// tier_query/tier_ascending_query_protocol_impl.rs
//
// Inherent impl of `TierAscendingQueryProtocol`.

use std::collections::HashMap;

use substrate_types::{DistanceBreakdown, RecallResult, RecallScore};
use substrate_types::row::RowId;

use crate::dp_or_reduce::{DPORReduction, DPParameters};
use crate::random_walks::SplitMix64;

use super::{PeerResponse, TierAscendingQueryProtocol};

impl TierAscendingQueryProtocol {
    /// Step 4 (peer side): apply Laplace noise to scores before
    /// returning. Confidence interval reflects noise scale.
    pub fn apply_dp_to_contribution(
        result: &RecallResult,
        budget: &DPParameters,
        rng_seed: u64,
    ) -> RecallResult {
        let mut rng = SplitMix64::new(rng_seed);
        let scale = 1.0 / budget.epsilon;
        let noised: Vec<RecallScore> = result.rows.iter()
            .map(|s| {
                let noise = DPORReduction::laplace_noise(scale, &mut rng) as f32;
                RecallScore::new(s.row_id, s.score + noise)
            })
            .collect();
        let ci_half = 1.96_f32 * scale as f32;
        RecallResult::new(
            noised,
            // Zero out the per-component breakdown. Forwarding the exact
            // breakdown (lattice, fingerprint, temporal, bitmap contributions)
            // leaks precise lane-level distances back to the originator even
            // though the scores were noised. Suppressing the breakdown at the
            // DP boundary prevents that side-channel. The originator's combine
            // step uses local.breakdown for its own exact breakdown, so
            // consumers that need attribution still have it for local results.
            DistanceBreakdown::ZERO,
            Some((-ci_half, ci_half)),
            result.primitive_name.clone(),
        )
    }

    /// Step 5: combine local exact + noisy peer responses. Union by
    /// RowId, sum scores, take widest CI.
    pub fn combine(local: &RecallResult, peers: &[PeerResponse]) -> RecallResult {
        // Accumulate scores keyed by RowId. RowId(u128) is Copy.
        let mut combined: HashMap<RowId, f32> = HashMap::new();
        for s in &local.rows {
            *combined.entry(s.row_id).or_insert(0.0) += s.score;
        }
        let mut widest_ci: Option<(f32, f32)> = None;
        for peer in peers {
            for s in &peer.contribution.rows {
                *combined.entry(s.row_id).or_insert(0.0) += s.score;
            }
            if let Some(ci) = peer.contribution.confidence_interval {
                let width = ci.1 - ci.0;
                let widest = widest_ci.map(|w| w.1 - w.0).unwrap_or(0.0);
                if widest_ci.is_none() || width > widest {
                    widest_ci = Some(ci);
                }
            }
        }
        let mut merged: Vec<RecallScore> = combined
            .into_iter()
            .map(|(row_id, score)| RecallScore::new(row_id, score))
            .collect();
        // Sort descending by score; tie-break by row_id ascending so
        // output is deterministic.
        merged.sort_by(|a, b| {
            b.score
                .partial_cmp(&a.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.row_id.0.cmp(&b.row_id.0))
        });
        RecallResult::new(
            merged,
            local.breakdown,
            widest_ci,
            local.primitive_name.clone(),
        )
    }
}
