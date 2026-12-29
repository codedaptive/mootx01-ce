//! `impl V2KnowledgeJournalError`: the named refusals and failures.

use super::V2KnowledgeJournalError;

impl V2KnowledgeJournalError {
    pub(super) fn failed(error: impl std::fmt::Debug) -> Self { Self::Failed(format!("{error:?}")) }
    pub(super) fn invalid(code: &str, path: &str, message: &str) -> Self {
        Self::InvalidArgument { code: code.to_owned(), path: path.to_owned(), message: message.to_owned() }
    }
    /// Every operation but the two fact reads reports a foreign estate with
    /// this message.
    pub fn estate_not_available() -> Self {
        Self::invalid("invalid_argument", "estate_id", "The requested estate is not available to this caller.")
    }
    /// Checked before the backend, so the two fact reads report a foreign
    /// estate with this one.
    pub fn estate_unavailable() -> Self {
        Self::invalid("invalid_argument", "estate_id", "The requested estate is unavailable.")
    }
    /// File fact: the source memory is missing or above the caller's
    /// ceiling, or the filed fact does not project for this caller.
    pub fn source_unavailable() -> Self {
        Self::Refused { code: "source_unavailable".to_owned(),
            message: "The supplied source memory is not available to this caller.".to_owned(), retryable: false }
    }
    /// Retire fact: the fact is missing or hidden from this caller.
    pub fn fact_unavailable() -> Self {
        Self::invalid("fact_unavailable", "fact_id", "The target fact is not available to this caller.")
    }
    /// Review fact: the fact is visible but has no review pending (a
    /// refusal, not an argument error; nothing was written).
    pub fn fact_not_provisional() -> Self {
        Self::Refused { code: "fact_not_provisional".to_owned(),
            message: "The target fact is not awaiting review: only a provisional extracted fact can be accepted or declined.".to_owned(),
            retryable: false }
    }
    /// Canonical page: the provider has no canonical fact query.
    pub fn canonical_fact_query_unavailable() -> Self {
        Self::Refused { code: "canonical_fact_query_unavailable".to_owned(),
            message: "Canonical fact enumeration is unavailable for this provider.".to_owned(), retryable: false }
    }
    /// Fact projection: the estate returned a fact id that is not a UUID.
    pub(super) fn non_uuid_fact_id() -> Self {
        Self::invalid("invalid_argument", "fact_id", "The estate returned a non-UUID fact identifier.")
    }
    /// A backend refusal keeps its own code on `file_fact` and `review_fact`
    /// only; on every other operation the generic handler reports
    /// `operation_failed`. The service applies this to lower results on those
    /// operations so the wire codes match.
    pub(super) fn uncaught(self) -> Self {
        match self { Self::Refused { message, .. } => Self::Failed(message), other => other }
    }
}
