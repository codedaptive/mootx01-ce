//! `V2KnowledgeJournalAuthority`: binds admission to the host's caller context.

use super::{V2KnowledgeJournalAdmission, V2KnowledgeJournalError, V2KnowledgeJournalOperation};

/// Binds admission to the host's caller context before any lower read or
/// write. A refusal is a [`V2KnowledgeJournalError::Refused`] and reaches
/// the caller with its own code. A caller-supplied estate id is never an
/// authorization grant; the service and lower check it against the admission.
pub trait V2KnowledgeJournalAuthority: Send + Sync {
    fn admit(&self, operation: V2KnowledgeJournalOperation) -> Result<V2KnowledgeJournalAdmission, V2KnowledgeJournalError>;
}
