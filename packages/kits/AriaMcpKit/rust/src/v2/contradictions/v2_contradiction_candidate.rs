use serde::{Deserialize, Serialize};

/// A publicly selectable finding. `candidate_id` is opaque and minted by the
/// server; source and target IDs remain metadata for the eventual atomic
/// revalidation boundary, never public selection identifiers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct V2ContradictionCandidate {
    pub candidate_id: String,
    pub source_memory_id: String,
    pub target_memory_id: String,
    pub tier: u8,
    pub rule_or_cue_version: String,
    pub renewal_identity: String,
    pub source_digest: String,
    pub evidence_digest: String,
}
