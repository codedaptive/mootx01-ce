use std::collections::BTreeMap;

use locus_kit::provenance::Sensitivity;
use uuid::Uuid;

use super::v2_contradiction_candidate::V2ContradictionCandidate;
use super::v2_contradiction_candidate_evidence::V2ContradictionCandidateEvidence;

pub fn candidate_evidence_from_drawers(
    candidates: &[V2ContradictionCandidate],
    drawers: &[locus_kit::drawer::Drawer],
) -> Result<Vec<V2ContradictionCandidateEvidence>, String> {
    let mut by_id: BTreeMap<String, &locus_kit::drawer::Drawer> = BTreeMap::new();
    for drawer in drawers {
        let Ok(id) = Uuid::parse_str(&drawer.id) else { continue };
        if by_id.insert(id.hyphenated().to_string(), drawer).is_some() {
            return Err("selected contradiction evidence is unavailable".to_owned());
        }
    }
    candidates
        .iter()
        .map(|candidate| {
            let source_id = Uuid::parse_str(&candidate.source_memory_id)
                .map_err(|_| "selected contradiction evidence is unavailable".to_owned())?
                .hyphenated()
                .to_string();
            let target_id = Uuid::parse_str(&candidate.target_memory_id)
                .map_err(|_| "selected contradiction evidence is unavailable".to_owned())?
                .hyphenated()
                .to_string();
            let source = by_id
                .get(&source_id)
                .ok_or_else(|| "selected contradiction evidence is unavailable".to_owned())?;
            let target = by_id
                .get(&target_id)
                .ok_or_else(|| "selected contradiction evidence is unavailable".to_owned())?;
            if !matches!(
                Sensitivity::from_provenance_fail_closed(source.provenance),
                Sensitivity::Normal | Sensitivity::Elevated
            ) || !matches!(
                Sensitivity::from_provenance_fail_closed(target.provenance),
                Sensitivity::Normal | Sensitivity::Elevated
            ) {
                return Err("selected contradiction evidence is unavailable".to_owned());
            }
            let (source_digest, evidence_digest) = locus_kit::drawer_store::conflict_proposal_digests(
                source,
                target,
                candidate.tier,
                &candidate.renewal_identity,
            );
            if source_digest != candidate.source_digest || evidence_digest != candidate.evidence_digest {
                return Err("selected contradiction evidence is unavailable".to_owned());
            }
            Ok(V2ContradictionCandidateEvidence {
                candidate_id: candidate.candidate_id.clone(),
                reason: candidate.rule_or_cue_version.clone(),
                source_memory_id: source_id,
                source_excerpt: source.content.chars().take(512).collect(),
                source_event_time: source.event_time,
                target_memory_id: target_id,
                target_excerpt: target.content.chars().take(512).collect(),
                target_event_time: target.event_time,
            })
        })
        .collect()
}
