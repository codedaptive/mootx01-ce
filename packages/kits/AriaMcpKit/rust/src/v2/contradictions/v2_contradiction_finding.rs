use serde::{Deserialize, Serialize};

/// Metadata supplied by the read-only tiered search adapter. It contains no
/// copied memory body: source and evidence digests must be computed by the
/// adapter from the exact strict reads that justified the finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct V2ContradictionFinding {
    pub source_memory_id: String,
    pub target_memory_id: String,
    pub tier: u8,
    pub rule_or_cue_version: String,
    pub renewal_identity: String,
    pub source_digest: String,
    pub evidence_digest: String,
}
