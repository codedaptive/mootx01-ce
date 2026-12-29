//! `impl V2KnowledgeJournalOperation`: each operation's tool name.

use super::{
    V2KnowledgeJournalOperation, CONNECTION_MAP_TOOL, CONNECTION_PROPOSALS_TOOL, CONNECTION_SEARCH_TOOL,
    FACT_SEARCH_TOOL, FACT_TIMELINE_TOOL, FILE_FACT_TOOL, READ_JOURNAL_TOOL, RETIRE_FACT_TOOL, REVIEW_FACT_TOOL,
    WRITE_JOURNAL_TOOL,
};

impl V2KnowledgeJournalOperation {
    pub const fn tool_name(self) -> &'static str { match self {
        Self::ConnectionSearch => CONNECTION_SEARCH_TOOL, Self::ConnectionMap => CONNECTION_MAP_TOOL,
        Self::ConnectionProposals => CONNECTION_PROPOSALS_TOOL,
        Self::FileFact => FILE_FACT_TOOL, Self::FactSearch => FACT_SEARCH_TOOL, Self::RetireFact => RETIRE_FACT_TOOL,
        Self::ReviewFact => REVIEW_FACT_TOOL,
        Self::FactTimeline => FACT_TIMELINE_TOOL, Self::WriteJournal => WRITE_JOURNAL_TOOL, Self::ReadJournal => READ_JOURNAL_TOOL,
    }}
}
