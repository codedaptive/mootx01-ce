//! `ConflictOutcomeKind`: the evaluation's outcome class.

// ---------------------------------------------------------------------------
// Outcomes + evaluator
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictOutcomeKind {
    InvalidInput,
    Irrelevant,
    Agreement,
    CompatiblePlurality,
    HistoricalSuccession,
    ProvenContradiction,
    CandidateReview,
}
