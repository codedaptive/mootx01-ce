/// Return-only evidence that lets a caller understand and select an opaque
/// contradiction candidate. This value is never stored in the retained
/// analysis cache; only candidate metadata and digests are retained there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ContradictionCandidateEvidence {
    pub candidate_id: String,
    pub reason: String,
    pub source_memory_id: String,
    pub source_excerpt: String,
    /// When the source memory's event happened (epoch millis); every row the
    /// AI picks from carries it.
    pub source_event_time: i64,
    pub target_memory_id: String,
    pub target_excerpt: String,
    pub target_event_time: i64,
}
