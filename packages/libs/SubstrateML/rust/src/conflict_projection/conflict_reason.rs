//! `ConflictReason`: the stable reason codes.

// ---------------------------------------------------------------------------
// Reason codes
// ---------------------------------------------------------------------------

/// Stable API spellings (SUBSTRATEML_SPEC §5.27, Reason codes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictReason {
    SameCoordinate,
    ValueEquivalent,
    ValuesExclusive,
    CardinalityMulti,
    ScopeMismatch,
    ScopeUnknown,
    ValidityOverlap,
    ValidityDisjoint,
    ValidityUnknown,
    AcceptedSupersession,
    SourceBelowThreshold,
    ParseAmbiguous,
    RuleUnknown,
    BucketTruncated,
}
