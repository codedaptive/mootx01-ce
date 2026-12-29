//! `ConflictOutcome`: the evaluation record.

use super::{ConflictOutcomeKind, ConflictReason};

/// The evaluation record (SUBSTRATEML_SPEC §5.27). No generated prose — explanations
/// are built from reason codes by callers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConflictOutcome {
    pub kind: ConflictOutcomeKind,
    pub result_id: String,
    pub rule_id: String,
    pub rule_version: u32,
    pub key: String,
    pub dimension: String,
    pub source_drawer_ids: Vec<String>,
    pub value_digests: Vec<String>,
    /// Canonical temporal-basis bytes of the two claims, sorted
    /// (`t:pt:`, `t:iv:`, or `t:unknown`; SUBSTRATEML_SPEC §5.27,
    /// Canonical serialization).
    pub temporal_bases: Vec<String>,
    pub reasons: Vec<ConflictReason>,
}
