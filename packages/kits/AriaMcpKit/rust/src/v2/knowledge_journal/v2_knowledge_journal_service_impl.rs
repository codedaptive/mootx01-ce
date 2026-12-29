//! `impl V2KnowledgeJournalService`: the ten operations.

use uuid::Uuid;

use super::{
    V2ConnectionMapRequest, V2ConnectionProposalsRequest, V2ConnectionSearchRequest, V2FactSearchRequest,
    V2FactTimelineRequest, V2FileFactRequest, V2KnowledgeJournalAdmission, V2KnowledgeJournalAuthority,
    V2KnowledgeJournalError, V2KnowledgeJournalLower, V2KnowledgeJournalOperation, V2KnowledgeJournalResult,
    V2KnowledgeJournalService, V2ReadJournalRequest, V2RetireFactRequest, V2ReviewFactRequest, V2WriteJournalRequest,
};

impl<A:V2KnowledgeJournalAuthority,L:V2KnowledgeJournalLower> V2KnowledgeJournalService<A,L>{
    fn admit(&self,op:V2KnowledgeJournalOperation)->Result<V2KnowledgeJournalAdmission,V2KnowledgeJournalError>{self.authority.admit(op)}
    fn fact_read_estate(a:&V2KnowledgeJournalAdmission,requested:Option<Uuid>)->Result<(),V2KnowledgeJournalError>{
        if requested.is_some_and(|id|id!=a.estate_id) {return Err(V2KnowledgeJournalError::estate_unavailable());}
        Ok(())
    }
    pub fn connection_search(&self,r:V2ConnectionSearchRequest)->Result<V2KnowledgeJournalResult,V2KnowledgeJournalError>{let a=self.admit(V2KnowledgeJournalOperation::ConnectionSearch)?;self.lower.connection_search(&a,&r).map(V2KnowledgeJournalResult::Tunnels).map_err(V2KnowledgeJournalError::uncaught)}
    pub fn connection_map(&self,r:V2ConnectionMapRequest)->Result<V2KnowledgeJournalResult,V2KnowledgeJournalError>{let a=self.admit(V2KnowledgeJournalOperation::ConnectionMap)?;self.lower.connection_map(&a,&r).map(V2KnowledgeJournalResult::Tunnels).map_err(V2KnowledgeJournalError::uncaught)}
    pub fn connection_proposals(&self,r:V2ConnectionProposalsRequest)->Result<V2KnowledgeJournalResult,V2KnowledgeJournalError>{let a=self.admit(V2KnowledgeJournalOperation::ConnectionProposals)?;self.lower.connection_proposals(&a,&r).map(V2KnowledgeJournalResult::Tunnels).map_err(V2KnowledgeJournalError::uncaught)}
    /// A lower refusal (`source_unavailable`) keeps its own code here.
    pub fn file_fact(&self,r:V2FileFactRequest)->Result<V2KnowledgeJournalResult,V2KnowledgeJournalError>{let a=self.admit(V2KnowledgeJournalOperation::FileFact)?;self.lower.file_fact(&a,&r).map(V2KnowledgeJournalResult::Fact)}
    pub fn fact_search(&self,r:V2FactSearchRequest)->Result<V2KnowledgeJournalResult,V2KnowledgeJournalError>{let a=self.admit(V2KnowledgeJournalOperation::FactSearch)?;Self::fact_read_estate(&a,r.estate_id)?;if let Some(q)=&r.canonical_query { return self.lower.canonical_fact_query(&a,q).map(V2KnowledgeJournalResult::CanonicalFacts).map_err(V2KnowledgeJournalError::uncaught); }self.lower.fact_search(&a,&r).map(V2KnowledgeJournalResult::Facts).map_err(V2KnowledgeJournalError::uncaught)}
    pub fn retire_fact(&self,r:V2RetireFactRequest)->Result<V2KnowledgeJournalResult,V2KnowledgeJournalError>{let a=self.admit(V2KnowledgeJournalOperation::RetireFact)?;self.lower.retire_fact(&a,&r).map(|_|V2KnowledgeJournalResult::Retired{fact_id:r.fact_id}).map_err(V2KnowledgeJournalError::uncaught)}
    /// Like `file_fact`, its lower refusal (`fact_not_provisional`) keeps its own
    /// code.
    pub fn review_fact(&self,r:V2ReviewFactRequest)->Result<V2KnowledgeJournalResult,V2KnowledgeJournalError>{let a=self.admit(V2KnowledgeJournalOperation::ReviewFact)?;self.lower.review_fact(&a,&r).map(|_|V2KnowledgeJournalResult::Reviewed{fact_id:r.fact_id,decision:r.decision})}
    pub fn fact_timeline(&self,r:V2FactTimelineRequest)->Result<V2KnowledgeJournalResult,V2KnowledgeJournalError>{let a=self.admit(V2KnowledgeJournalOperation::FactTimeline)?;Self::fact_read_estate(&a,r.estate_id)?;if let Some(q)=&r.canonical_query { return self.lower.canonical_fact_query(&a,q).map(V2KnowledgeJournalResult::CanonicalFacts).map_err(V2KnowledgeJournalError::uncaught); }self.lower.fact_timeline(&a,&r).map(V2KnowledgeJournalResult::Facts).map_err(V2KnowledgeJournalError::uncaught)}
    pub fn write_journal(&self,r:V2WriteJournalRequest)->Result<V2KnowledgeJournalResult,V2KnowledgeJournalError>{let a=self.admit(V2KnowledgeJournalOperation::WriteJournal)?;self.lower.write_journal(&a,&r).map(V2KnowledgeJournalResult::JournalEntry).map_err(V2KnowledgeJournalError::uncaught)}
    pub fn read_journal(&self,r:V2ReadJournalRequest)->Result<V2KnowledgeJournalResult,V2KnowledgeJournalError>{let a=self.admit(V2KnowledgeJournalOperation::ReadJournal)?;self.lower.read_journal(&a,&r).map(V2KnowledgeJournalResult::JournalEntries).map_err(V2KnowledgeJournalError::uncaught)}
}
