//! `SelectedKnowledgeJournalAuthority`'s `V2KnowledgeJournalAuthority` impl.

use super::*;

impl crate::v2::knowledge_journal::V2KnowledgeJournalAuthority
    for SelectedKnowledgeJournalAuthority<'_>
{
    /// Admission never refuses: the journal service runs with an allow-all
    /// access gate. A foreign `estate_id` is judged by the service and lower
    /// (`invalid_argument`). The admission carries the entry point's
    /// `caller_binding`, which fact writes record as their caller.
    fn admit(
        &self,
        _operation: crate::v2::knowledge_journal::V2KnowledgeJournalOperation,
    ) -> Result<
        crate::v2::knowledge_journal::V2KnowledgeJournalAdmission,
        crate::v2::knowledge_journal::V2KnowledgeJournalError,
    > {
        let estate = &self.registry.default;
        Ok(crate::v2::knowledge_journal::V2KnowledgeJournalAdmission {
            estate_id: estate.estate_id,
            estate_handle: estate.handle.clone(),
            caller_binding: self.caller_binding.to_owned(),
            maximum_sensitivity: self.maximum_sensitivity,
            // Not restricted to exportable rows.
            exportable_only: false,
            now_millis: self.now_millis,
            live_grant_id: self.live_grant_id,
        })
    }
}
