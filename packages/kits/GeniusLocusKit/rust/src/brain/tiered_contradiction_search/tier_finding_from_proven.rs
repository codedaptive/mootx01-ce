// `tier_finding_from_proven`: maps one typed proven finding into the tier-1
// report shape.

use super::{ordered_pair, tiered_pair_key, ContradictionTier, TierFinding};
use crate::brain::conflict_projection_sweep::ConflictFinding;

/// Map one typed proven finding into the tier-1 report shape, carrying
/// the sweep's sensitivity ceiling through unchanged. The caller
/// guards `source_drawer_ids.len() == 2` before ranking (the evaluator
/// always emits exactly two sorted ids for a pairwise outcome), so the
/// indexing here cannot panic through the verb.
pub fn tier_finding_from_proven(finding: &ConflictFinding) -> TierFinding {
    let ids = &finding.outcome.source_drawer_ids;
    let (a, b) = ordered_pair(&ids[0], &ids[1]);
    TierFinding {
        tier: ContradictionTier::TypedProven,
        pair_key: tiered_pair_key(&a, &b),
        drawer_a: a,
        drawer_b: b,
        cue_kind: None,
        rule_id: Some(finding.outcome.rule_id.clone()),
        rule_version: Some(finding.outcome.rule_version.to_string()),
        score: None,
        source_snippet: None,
        target_snippet: None,
        result_id: Some(finding.outcome.result_id.clone()),
        coordinate_digest: Some(finding.outcome.coordinate_digest()),
        sensitivity_ceiling_raw: Some(finding.sensitivity_ceiling_raw),
    }
}
