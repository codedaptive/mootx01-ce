//! `ConflictSignature`: a source-grounded normalized claim.

use super::{ConflictClaimStatus, TemporalBasis, TypedConflictValue};

/// A source-grounded normalized claim (SUBSTRATEML_SPEC §5.27).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConflictSignature {
    pub key: String,
    pub dimension: String,
    pub value: TypedConflictValue,
    pub source_drawer_id: String,
    /// Transaction time (KGFact.filed_at), epoch seconds.
    pub transaction_time: i64,
    pub validity: TemporalBasis,
    pub status: ConflictClaimStatus,
    pub rule_id: String,
    pub rule_version: u32,
    pub extractor_id: Option<String>,
    pub evidence_locator: Option<String>,
}
