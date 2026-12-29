//! `V2KnowledgeJournalLower`: the typed lower authority for the whole family.

use locus_kit::fact_query::{FactQuery, FactQueryPage};

use super::{
    V2ConnectionMapRequest, V2ConnectionProposalsRequest, V2ConnectionSearchRequest, V2FactSearchRequest,
    V2FactTimelineRequest, V2FileFactRequest, V2JournalEntry, V2KnowledgeFact, V2KnowledgeJournalAdmission,
    V2KnowledgeJournalError, V2KnowledgeTunnel, V2ReadJournalRequest, V2RetireFactRequest, V2ReviewFactRequest,
    V2WriteJournalRequest,
};

/// Typed lower authority for the whole family. Each method validates the
/// request's estate and returns a typed failure.
pub trait V2KnowledgeJournalLower: Send+Sync {
    /// The default has no canonical fact query and reports
    /// `canonical_fact_query_unavailable`.
    fn canonical_fact_query(&self, _admission: &V2KnowledgeJournalAdmission, _query: &FactQuery) -> Result<FactQueryPage, V2KnowledgeJournalError> {
        Err(V2KnowledgeJournalError::canonical_fact_query_unavailable())
    }
    fn connection_search(&self, admission:&V2KnowledgeJournalAdmission, request:&V2ConnectionSearchRequest)->Result<Vec<V2KnowledgeTunnel>,V2KnowledgeJournalError>;
    fn connection_map(&self, admission:&V2KnowledgeJournalAdmission, request:&V2ConnectionMapRequest)->Result<Vec<V2KnowledgeTunnel>,V2KnowledgeJournalError>;
    fn connection_proposals(&self, admission:&V2KnowledgeJournalAdmission, request:&V2ConnectionProposalsRequest)->Result<Vec<V2KnowledgeTunnel>,V2KnowledgeJournalError>;
    fn file_fact(&self, admission:&V2KnowledgeJournalAdmission, request:&V2FileFactRequest)->Result<V2KnowledgeFact,V2KnowledgeJournalError>;
    fn fact_search(&self, admission:&V2KnowledgeJournalAdmission, request:&V2FactSearchRequest)->Result<Vec<V2KnowledgeFact>,V2KnowledgeJournalError>;
    fn retire_fact(&self, admission:&V2KnowledgeJournalAdmission, request:&V2RetireFactRequest)->Result<(),V2KnowledgeJournalError>;
    fn review_fact(&self, admission:&V2KnowledgeJournalAdmission, request:&V2ReviewFactRequest)->Result<(),V2KnowledgeJournalError>;
    fn fact_timeline(&self, admission:&V2KnowledgeJournalAdmission, request:&V2FactTimelineRequest)->Result<Vec<V2KnowledgeFact>,V2KnowledgeJournalError>;
    fn write_journal(&self, admission:&V2KnowledgeJournalAdmission, request:&V2WriteJournalRequest)->Result<V2JournalEntry,V2KnowledgeJournalError>;
    fn read_journal(&self, admission:&V2KnowledgeJournalAdmission, request:&V2ReadJournalRequest)->Result<Vec<V2JournalEntry>,V2KnowledgeJournalError>;
}
