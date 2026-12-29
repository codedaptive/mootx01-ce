#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2ContradictionCacheError {
    InvalidAnalysisReference,
    DuplicateAnalysisReference,
    CandidateLimitExceeded,
    CandidateIdentityCountMismatch,
    DuplicateCandidateIdentity,
    InvalidCandidateTier,
    NonCanonicalCandidatePair,
    IncompleteCandidateEvidence,
    RetainedStateLimitExceeded,
    RetainedStateEncodingFailed,
}
