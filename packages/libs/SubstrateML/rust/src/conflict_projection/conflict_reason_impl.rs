//! Inherent impl of `ConflictReason`: its stable API spelling.

use super::ConflictReason;

impl ConflictReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::SameCoordinate => "same_coordinate",
            Self::ValueEquivalent => "value_equivalent",
            Self::ValuesExclusive => "values_exclusive",
            Self::CardinalityMulti => "cardinality_multi",
            Self::ScopeMismatch => "scope_mismatch",
            Self::ScopeUnknown => "scope_unknown",
            Self::ValidityOverlap => "validity_overlap",
            Self::ValidityDisjoint => "validity_disjoint",
            Self::ValidityUnknown => "validity_unknown",
            Self::AcceptedSupersession => "accepted_supersession",
            Self::SourceBelowThreshold => "source_below_threshold",
            Self::ParseAmbiguous => "parse_ambiguous",
            Self::RuleUnknown => "rule_unknown",
            Self::BucketTruncated => "bucket_truncated",
        }
    }
}
