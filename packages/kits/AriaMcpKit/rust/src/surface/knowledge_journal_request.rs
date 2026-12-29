//! `KnowledgeJournalRequest`: the decoded connection, fact and journal operations of the selected v2 surface.

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum KnowledgeJournalRequest {
    ConnectionSearch(crate::v2::knowledge_journal::V2ConnectionSearchRequest),
    ConnectionMap(crate::v2::knowledge_journal::V2ConnectionMapRequest),
    ConnectionProposals(crate::v2::knowledge_journal::V2ConnectionProposalsRequest),
    FileFact(crate::v2::knowledge_journal::V2FileFactRequest),
    FactSearch(crate::v2::knowledge_journal::V2FactSearchRequest),
    RetireFact(crate::v2::knowledge_journal::V2RetireFactRequest),
    ReviewFact(crate::v2::knowledge_journal::V2ReviewFactRequest),
    FactTimeline(crate::v2::knowledge_journal::V2FactTimelineRequest),
    WriteJournal(crate::v2::knowledge_journal::V2WriteJournalRequest),
    ReadJournal(crate::v2::knowledge_journal::V2ReadJournalRequest),
}
