use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use uuid::Uuid;

use super::v2_contradiction_analysis_binding::V2ContradictionAnalysisBinding;
use super::v2_contradiction_finding::V2ContradictionFinding;

/// Run only GeniusLocusKit's read-only tiered search and retain its exact
/// lower-row evidence digests. No filing hunter or text renderer participates.
pub fn hunt_from_coordinator(
    coordinator: &Arc<Mutex<genius_locus_kit::coordinator::EstateCoordinator>>,
    handle: &genius_locus_kit::handle::EstateHandle,
    binding: &V2ContradictionAnalysisBinding,
    limit: usize,
    now_ms: i64,
) -> Result<Vec<V2ContradictionFinding>, String> {
    use genius_locus_kit::brain::tiered_contradiction_search::ContradictionTier;
    if Uuid::from_bytes(handle.estate_uuid) != binding.estate_id {
        return Err("the selected estate is unavailable".to_owned());
    }
    let coordinator = coordinator.lock().map_err(|_| "estate coordinator lock poisoned".to_owned())?;
    // Discovery must not silently shrink to a fixed 50 most recent memories.
    let report = coordinator.tiered_contradiction_search(handle, None, limit, "minilm-v6", 1_000, now_ms)
        .map_err(|error| format!("tiered contradiction search failed: {error:?}"))?;
    let drawers = coordinator.all_drawers(handle)
        .map_err(|error| format!("contradiction drawer inventory failed: {error:?}"))?;
    let by_id: BTreeMap<&str, &locus_kit::drawer::Drawer> = drawers.iter().map(|drawer| (drawer.id.as_str(), drawer)).collect();
    report.tier1.into_iter().chain(report.tier2).chain(report.tier3).take(limit).map(|finding| {
        let source = by_id.get(finding.drawer_a.as_str()).ok_or_else(|| "selected contradiction evidence is unavailable".to_owned())?;
        let target = by_id.get(finding.drawer_b.as_str()).ok_or_else(|| "selected contradiction evidence is unavailable".to_owned())?;
        if source.tombstoned_at.is_some() || target.tombstoned_at.is_some() {
            return Err("selected contradiction evidence is unavailable".to_owned());
        }
        let tier = finding.tier.raw_value();
        let renewal_identity = match finding.tier {
            ContradictionTier::TypedProven => format!("dcp: {}@{}", finding.rule_id.as_deref().ok_or_else(|| "typed contradiction rule missing".to_owned())?, finding.rule_version.as_deref().ok_or_else(|| "typed contradiction rule version missing".to_owned())?),
            ContradictionTier::LexicalStructural => format!("tier2:{}@{}", finding.cue_kind.as_deref().ok_or_else(|| "lexical contradiction cue missing".to_owned())?, genius_locus_kit::brain::conflict_projection_sweep::CONFLICT_CUE_VERSION),
            ContradictionTier::LexicalValue => format!("tier3:{}@{}", finding.cue_kind.as_deref().ok_or_else(|| "lexical contradiction cue missing".to_owned())?, genius_locus_kit::brain::conflict_projection_sweep::CONFLICT_CUE_VERSION),
        };
        let (source_digest, evidence_digest) = locus_kit::drawer_store::conflict_proposal_digests(source, target, tier, &renewal_identity);
        Ok(V2ContradictionFinding {
            source_memory_id: source.id.clone(), target_memory_id: target.id.clone(), tier,
            rule_or_cue_version: renewal_identity.clone(), renewal_identity, source_digest, evidence_digest,
        })
    }).collect()
}
