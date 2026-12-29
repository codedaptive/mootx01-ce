//! `V2KnowledgeJournalResult`: the typed result of one operation.

use locus_kit::fact_query::FactQueryPage;
use uuid::Uuid;

use super::{V2JournalEntry, V2KnowledgeFact, V2KnowledgeTunnel, V2ReviewDecision};

#[derive(Debug,Clone,PartialEq)] pub enum V2KnowledgeJournalResult { Tunnels(Vec<V2KnowledgeTunnel>), Fact(V2KnowledgeFact), Facts(Vec<V2KnowledgeFact>), CanonicalFacts(FactQueryPage), Retired{fact_id:Uuid}, Reviewed{fact_id:Uuid,decision:V2ReviewDecision}, JournalEntry(V2JournalEntry), JournalEntries(Vec<V2JournalEntry>) }
