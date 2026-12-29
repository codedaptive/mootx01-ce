#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactGroundingRejection {
    ResponseIdentityMismatch,
    SourceDigestMismatch,
    TooManyCandidates,
    EmptyField,
    FieldTooLong,
    InvalidConfidence,
    EvidenceNotFound,
    EvidenceOutsideSelectedSpans,
    AmbiguousEvidence,
    UnsupportedValues,
    Duplicate,
}
