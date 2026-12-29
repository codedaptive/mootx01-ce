//! The reply route of a knowledge-journal result.

use crate::v2::knowledge_journal::{
    V2KnowledgeJournalResult, CONNECTION_MAP_TOOL, CONNECTION_PROPOSALS_TOOL, FACT_TIMELINE_TOOL,
};
use crate::v2::write_confirmation::{V2FactFilingConfirmation, V2JournalWriteConfirmation};

use super::reply_route::ReplyRoute;

/// A read replies with its operation-owned text (R-178; canonical pages
/// differ); each write (file, retire and review a fact, write the journal)
/// replies through its confirmation builder.
pub(super) fn knowledge_journal_route(tool: &str, result: &V2KnowledgeJournalResult) -> ReplyRoute {
    let text = match result {
        V2KnowledgeJournalResult::Tunnels(edges) if tool == CONNECTION_PROPOSALS_TOOL =>
            format!("Found {} proposed connections.", edges.len()),
        V2KnowledgeJournalResult::Tunnels(edges) => format!("{} {} authorized connections.",
            if tool == CONNECTION_MAP_TOOL { "Mapped" } else { "Found" }, edges.len()),
        V2KnowledgeJournalResult::Facts(facts) => format!("{} {} authorized facts.",
            if tool == FACT_TIMELINE_TOOL { "Read" } else { "Found" }, facts.len()),
        V2KnowledgeJournalResult::CanonicalFacts(page) => format!("Read {} authorized canonical facts.", page.facts.len()),
        V2KnowledgeJournalResult::JournalEntries(entries) => format!("Read {} authorized journal entries.", entries.len()),
        V2KnowledgeJournalResult::Fact(_) => return ReplyRoute::Write(V2FactFilingConfirmation::file),
        V2KnowledgeJournalResult::Retired { .. } => return ReplyRoute::Write(V2FactFilingConfirmation::retire),
        V2KnowledgeJournalResult::Reviewed { .. } => return ReplyRoute::Write(V2FactFilingConfirmation::review),
        V2KnowledgeJournalResult::JournalEntry(_) => return ReplyRoute::Write(V2JournalWriteConfirmation::write),
    };
    ReplyRoute::AsIs(text)
}
