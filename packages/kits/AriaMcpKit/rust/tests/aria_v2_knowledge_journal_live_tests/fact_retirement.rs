// codechi:test rit
use crate::test_support::SelectedV2Session;

use aria_mcp::v2::knowledge_journal::{
    V2FactSearchRequest, V2FactTimelineRequest, V2FileFactRequest, V2KnowledgeFact,
    V2KnowledgeJournalError, V2KnowledgeJournalResult, V2RetireFactRequest,
};
use locus_kit::adjectives::State;
use locus_kit::tunnel_operational::TunnelKind;
use uuid::Uuid;

use super::support::{
    file_memory, hide, live_service, plant_tunnel, session, set_bitmap, stored_drawer, LiveService,
    FACT_EVENT_MILLIS,
};

/// Marks a drawer superseded (bits 0-5).
fn supersede(session: &SelectedV2Session, id: Uuid) {
    let drawer = stored_drawer(session, id);
    set_bitmap(session, id, (drawer.adjective_bitmap & !63) | State::Superseded.raw_value());
    assert_eq!(stored_drawer(session, id).state(), State::Superseded, "setup: the drawer is superseded");
}

fn file_fact(service: &LiveService, subject: &str, source: Uuid) -> V2KnowledgeFact {
    match service.file_fact(V2FileFactRequest {
        subject: subject.to_owned(), predicate: "age".to_owned(), object: "36".to_owned(),
        source_memory_id: Some(source), event_time_millis: Some(FACT_EVENT_MILLIS), estate_id: None,
    }) {
        Ok(V2KnowledgeJournalResult::Fact(fact)) => fact,
        other => panic!("file_fact must file the fact: {other:?}"),
    }
}

fn timeline(service: &LiveService, subject: &str) -> Vec<V2KnowledgeFact> {
    match service.fact_timeline(V2FactTimelineRequest {
        canonical_query: None, subject: subject.to_owned(), predicate: None, limit: 50, estate_id: None,
    }) {
        Ok(V2KnowledgeJournalResult::Facts(facts)) => facts,
        other => panic!("fact_timeline must answer: {other:?}"),
    }
}

fn search(service: &LiveService, query: &str) -> Vec<V2KnowledgeFact> {
    match service.fact_search(V2FactSearchRequest {
        canonical_query: None, query: Some(query.to_owned()), subject: None, predicate: None, object: None,
        limit: 50, estate_id: None, review_state: None, source_id_exact: None, subject_exact: None,
    }) {
        Ok(V2KnowledgeJournalResult::Facts(facts)) => facts,
        other => panic!("fact_search must answer: {other:?}"),
    }
}

/// Filing a fact projects its source's metadata as read from the drawer.
/// Once the source is superseded, the timeline reads the new source state and
/// its visible successor at read time, the fact can still be retired, and the
/// timeline then shows it withdrawn while fact search omits it.
#[test]
fn knowledge_journal_lower_projects_source_metadata_and_retires_superseded_fact() {
    let session = session();
    let service = live_service(&session);
    let source = file_memory(&session, "Ada Lovelace source memory");
    let successor = file_memory(&session, "Ada Lovelace successor memory");
    let drawer = stored_drawer(&session, source);

    let filed = file_fact(&service, "AdaLovelace", source);
    assert_eq!(filed.source_memory_id, Some(source), "the fact names its source");
    assert_eq!(filed.event_time_millis, FACT_EVENT_MILLIS, "the fact carries the caller's event time");
    assert_eq!(filed.state, "active");
    assert_eq!(filed.source_state.as_deref(), Some("active"), "the source state is read from the drawer");
    assert_eq!(filed.source_filed_at_millis, Some(drawer.filed_at), "the source filing time is the drawer's");
    assert_eq!(filed.source_event_time_millis, Some(drawer.event_time), "the source event time is the drawer's");
    assert_eq!(filed.source_superseded_by, Some(vec![]), "an active source has no successors");

    supersede(&session, source);
    plant_tunnel(&session, "d4e5f6a7-b8c9-4d0e-9f1a-3b4c5d6e7f80", successor, source, TunnelKind::Supersedes);

    let rows = timeline(&service, "AdaLovelace");
    assert_eq!(rows.len(), 1, "the fact of a superseded source stays on the timeline: {rows:?}");
    assert_eq!(rows[0].fact_id, filed.fact_id);
    assert_eq!(rows[0].state, "active");
    assert_eq!(rows[0].source_state.as_deref(), Some("superseded"), "the source state is read at read time");
    assert_eq!(rows[0].source_superseded_by, Some(vec![successor]), "the visible successor is projected");
    assert_eq!(rows[0].source_filed_at_millis, Some(drawer.filed_at));
    assert_eq!(rows[0].source_event_time_millis, Some(drawer.event_time));
    assert_eq!(rows[0].event_time_millis, FACT_EVENT_MILLIS);

    let retired = service.retire_fact(V2RetireFactRequest { fact_id: filed.fact_id, reason: Some("superseded".to_owned()), estate_id: None })
        .expect("a fact whose source is superseded but visible can be retired");
    assert_eq!(retired, V2KnowledgeJournalResult::Retired { fact_id: filed.fact_id });

    let after = timeline(&service, "AdaLovelace");
    assert_eq!(after.len(), 1, "the retired fact stays on the timeline: {after:?}");
    assert_eq!(after[0].state, "withdrawn", "the timeline shows the fact retired");
    assert_eq!(after[0].source_state.as_deref(), Some("superseded"));
    assert!(search(&service, "AdaLovelace").is_empty(), "fact search omits a retired fact");
}

/// A fact whose source drawer is above the caller's ceiling is hidden, so
/// retiring it is `fact_unavailable` and it stays active below the surface.
#[test]
fn hidden_source_fact_cannot_be_retired_and_stays_active() {
    let session = session();
    let service = live_service(&session);
    let source = file_memory(&session, "Grace Hopper source memory");
    let filed = file_fact(&service, "GraceHopper", source);
    assert_eq!(search(&service, "GraceHopper").len(), 1, "setup: the fact is visible before its source is hidden");

    hide(&session, source);
    assert!(search(&service, "GraceHopper").is_empty(), "a hidden source hides its fact");
    let refused = service.retire_fact(V2RetireFactRequest { fact_id: filed.fact_id, reason: None, estate_id: None })
        .expect_err("a fact with a hidden source cannot be retired");
    assert_eq!(refused, V2KnowledgeJournalError::InvalidArgument {
        code: "fact_unavailable".to_owned(), path: "fact_id".to_owned(),
        message: "The target fact is not available to this caller.".to_owned(),
    });

    let facts = session.coord.lock().expect("coordinator lock")
        .recall_kg_facts(&session.default.handle).expect("recall_kg_facts");
    let stored = facts.iter().find(|f| Uuid::parse_str(&f.id).is_ok_and(|id| id == filed.fact_id))
        .expect("the refused fact is still among the active facts");
    assert_eq!(stored.state(), State::Active, "the refused fact stays active");
}
