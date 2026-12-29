//! `validate_estate`: a caller-supplied estate must be the admitted one.

use uuid::Uuid;

use super::{V2KnowledgeJournalAdmission, V2KnowledgeJournalError};

/// A caller-supplied estate must be the admitted one. The admission carries
/// the estate id and its handle together (the registry's public estate id is
/// not the handle's internal UUID), so that pairing is the authority's to make
/// and is not re-checked here.
pub(super) fn validate_estate(a: &V2KnowledgeJournalAdmission, requested: Option<Uuid>) -> Result<(), V2KnowledgeJournalError> {
    if requested.is_some_and(|id| id != a.estate_id) {
        return Err(V2KnowledgeJournalError::estate_not_available());
    }
    Ok(())
}
