use crate::drawer_store::FiledConflictProposalOutcome;

/// A contradiction-proposal batch files every request or none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AtomicConflictProposalBatchOutcome {
    /// One result per request in input order; empty input needs no transaction.
    Filed(Vec<FiledConflictProposalOutcome>),
    /// The first stale request's zero-based index; the entire batch rolled back.
    Stale { index: usize },
}
