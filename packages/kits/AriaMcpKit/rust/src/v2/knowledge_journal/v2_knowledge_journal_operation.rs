//! `V2KnowledgeJournalOperation`: the knowledge and journal operations.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum V2KnowledgeJournalOperation { ConnectionSearch, ConnectionMap, ConnectionProposals, FileFact, FactSearch, RetireFact, ReviewFact, FactTimeline, WriteJournal, ReadJournal }
