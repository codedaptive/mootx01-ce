//! `V2KnowledgeJournalError`: why a knowledge or journal operation did not complete.

/// Why a knowledge or journal operation did not complete;
/// `surface::execute_knowledge_journal` renders each variant to its wire code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum V2KnowledgeJournalError {
    /// An operational refusal rendered with its own code and retryability:
    /// an authority refusal on any operation, or `source_unavailable` on file
    /// fact (see [`V2KnowledgeJournalService`]).
    Refused { code: String, message: String, retryable: bool },
    /// A caller argument names something unavailable. The selected
    /// dispatcher renders every JSON-RPC `invalidParams` error as refusal
    /// `invalid_argument`, retryable false, carrying `message`. So `code`
    /// (`invalid_argument`, or `fact_unavailable` on retire) and `path` reach
    /// direct service callers only.
    InvalidArgument { code: String, path: String, message: String },
    /// Any other failure below the service (store, coordinator lock). Rendered
    /// `operation_failed`, retryable false.
    Failed(String),
}
