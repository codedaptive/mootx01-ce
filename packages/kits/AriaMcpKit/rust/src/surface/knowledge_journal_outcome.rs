//! `knowledge_journal_outcome`: one knowledge-journal request read under an
//! explicit sensitivity ceiling, before rendering.

use super::*;

/// The tool, effect and typed service result of one knowledge-journal
/// request read under `maximum_sensitivity`, before rendering, so a caller
/// with its own failure mapping can render it. `caller_binding` is the
/// identity the entry point chose, which fact writes record as their caller.
/// `live_grant_id` is the live grant that lifts the ceiling, if any; only
/// with one are the restricted and secret drawers a read serves audited.
pub(crate) fn knowledge_journal_outcome(
    request: KnowledgeJournalRequest,
    registry: &crate::estate_registry::EstateRegistry,
    caller_binding: &str,
    maximum_sensitivity: locus_kit::adjectives::AdjectiveSensitivity,
    live_grant_id: Option<Uuid>,
    now_millis: i64,
) -> (
    &'static str,
    crate::v2::operation::V2OperationEffect,
    Result<crate::v2::knowledge_journal::V2KnowledgeJournalResult, crate::v2::knowledge_journal::V2KnowledgeJournalError>,
) {
    use crate::v2::knowledge_journal::{CoordinatorKnowledgeJournalLower, V2KnowledgeJournalService};
    let service = V2KnowledgeJournalService::new(
        SelectedKnowledgeJournalAuthority {
            registry,
            caller_binding,
            now_millis,
            maximum_sensitivity,
            live_grant_id,
        },
        CoordinatorKnowledgeJournalLower::new(Arc::clone(&registry.default.coord)),
    );
    // Fact search and fact timeline apply the call's start_date / end_date
    // window in the service. A malformed bound comes back as
    // `V2KnowledgeJournalError::InvalidArgument` and is rendered by
    // `render_knowledge_journal` as the `invalid_argument` refusal.
    match request {
        KnowledgeJournalRequest::ConnectionSearch(request) => (
            crate::v2::knowledge_journal::CONNECTION_SEARCH_TOOL,
            crate::v2::operation::V2OperationEffect::Read,
            service.connection_search(request),
        ),
        KnowledgeJournalRequest::ConnectionMap(request) => (
            crate::v2::knowledge_journal::CONNECTION_MAP_TOOL,
            crate::v2::operation::V2OperationEffect::Read,
            service.connection_map(request),
        ),
        KnowledgeJournalRequest::ConnectionProposals(request) => (
            crate::v2::knowledge_journal::CONNECTION_PROPOSALS_TOOL,
            crate::v2::operation::V2OperationEffect::Read,
            service.connection_proposals(request),
        ),
        KnowledgeJournalRequest::FileFact(request) => (
            crate::v2::knowledge_journal::FILE_FACT_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.file_fact(request),
        ),
        KnowledgeJournalRequest::FactSearch(request) => (
            crate::v2::knowledge_journal::FACT_SEARCH_TOOL,
            crate::v2::operation::V2OperationEffect::Read,
            service.fact_search(request),
        ),
        KnowledgeJournalRequest::RetireFact(request) => (
            crate::v2::knowledge_journal::RETIRE_FACT_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.retire_fact(request),
        ),
        KnowledgeJournalRequest::ReviewFact(request) => (
            crate::v2::knowledge_journal::REVIEW_FACT_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.review_fact(request),
        ),
        KnowledgeJournalRequest::FactTimeline(request) => (
            crate::v2::knowledge_journal::FACT_TIMELINE_TOOL,
            crate::v2::operation::V2OperationEffect::Read,
            service.fact_timeline(request),
        ),
        KnowledgeJournalRequest::WriteJournal(request) => (
            crate::v2::knowledge_journal::WRITE_JOURNAL_TOOL,
            crate::v2::operation::V2OperationEffect::Write,
            service.write_journal(request),
        ),
        KnowledgeJournalRequest::ReadJournal(request) => (
            crate::v2::knowledge_journal::READ_JOURNAL_TOOL,
            crate::v2::operation::V2OperationEffect::Read,
            service.read_journal(request),
        ),
    }
}
