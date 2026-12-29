// `rank_and_trim_tier1`: ranks the tier-1 lane by endpoint recency and trims
// it to `top_k`.

use std::collections::HashMap;

use super::{tier_finding_from_proven, TierFinding};
use crate::brain::conflict_projection_sweep::ConflictFinding;

/// Rank + trim the tier-1 lane. Tier 1 has NO score — proofs do not
/// come in strengths at this surface — so the lane ranks by the most
/// recent endpoint event time (newest first): the proof whose evidence
/// is freshest answers "what contradicts right now" best. Event times
/// are EPOCH SECONDS (the sweep's KI-003 identity domain).
/// Tie-break: `result_id` ascending — stable and pair-order-invariant by construction.
///
/// A finding with NO resolvable endpoint event time ranks oldest
/// (`i64::MIN`): a hydration gap is not evidence of recency, and
/// pushing unresolved findings down keeps them from crowding out
/// findings with real timestamps. They are still returned when room
/// remains — resolution failure redacts rank, not existence.
pub fn rank_and_trim_tier1(
    findings: &[ConflictFinding],
    event_time_seconds_by_source_drawer: &HashMap<String, i64>,
    top_k: usize,
) -> Vec<TierFinding> {
    let mut keyed: Vec<(&ConflictFinding, i64)> = findings
        .iter()
        .map(|f| {
            let latest = f
                .outcome
                .source_drawer_ids
                .iter()
                .filter_map(|id| event_time_seconds_by_source_drawer.get(id).copied())
                .max()
                .unwrap_or(i64::MIN);
            (f, latest)
        })
        .collect();
    keyed.sort_by(|(fa, ka), (fb, kb)| {
        kb.cmp(ka)
            .then_with(|| fa.outcome.result_id.cmp(&fb.outcome.result_id))
    });
    keyed
        .into_iter()
        .take(top_k)
        .map(|(f, _)| tier_finding_from_proven(f))
        .collect()
}
