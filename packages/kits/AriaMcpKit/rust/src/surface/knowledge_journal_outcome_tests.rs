// codechi:test rit
use super::{knowledge_journal_outcome, KnowledgeJournalRequest};
use crate::{estate_registry::EstateRegistry, v2::{knowledge_journal::{V2ReadJournalRequest, V2WriteJournalRequest}, operation::V2OperationEffect}};
use locus_kit::adjectives::AdjectiveSensitivity;

#[test]
fn read_journal_has_read_effect_and_name() {
    let registry = EstateRegistry::new_inmemory();
    let (tool, effect, _) = knowledge_journal_outcome(
        KnowledgeJournalRequest::ReadJournal(V2ReadJournalRequest { limit: 10, before_millis: None, after_millis: None, estate_id: None }),
        &registry, &registry.server_identity, AdjectiveSensitivity::Elevated, None, 1_700_000_000_000,
    );
    assert_eq!(tool, "moot_read_journal");
    assert_eq!(effect, V2OperationEffect::Read);
}

#[test]
fn write_journal_has_write_effect_and_name() {
    let registry = EstateRegistry::new_inmemory();
    let (tool, effect, _) = knowledge_journal_outcome(
        KnowledgeJournalRequest::WriteJournal(V2WriteJournalRequest { content: "sample".into(), entry_time_millis: None, tags: None, estate_id: None }),
        &registry, &registry.server_identity, AdjectiveSensitivity::Elevated, None, 1_700_000_000_000,
    );
    assert_eq!(tool, "moot_write_journal");
    assert_eq!(effect, V2OperationEffect::Write);
}
