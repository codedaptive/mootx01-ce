use super::v2_contradiction_candidate::V2ContradictionCandidate;
use super::v2_contradiction_finding::V2ContradictionFinding;

impl V2ContradictionCandidate {
    pub(super) fn from_finding(candidate_id: String, finding: V2ContradictionFinding) -> Self {
        Self {
            candidate_id,
            source_memory_id: finding.source_memory_id,
            target_memory_id: finding.target_memory_id,
            tier: finding.tier,
            rule_or_cue_version: finding.rule_or_cue_version,
            renewal_identity: finding.renewal_identity,
            source_digest: finding.source_digest,
            evidence_digest: finding.evidence_digest,
        }
    }
}
