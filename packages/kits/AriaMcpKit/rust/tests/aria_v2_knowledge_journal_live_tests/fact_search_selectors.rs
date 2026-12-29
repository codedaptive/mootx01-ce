// codechi:test rit
use crate::test_support::SelectedV2Session;

use serving_lib::JsonValue;
use aria_mcp::v2::knowledge_journal::{V2FactSearchRequest, V2FileFactRequest, V2KnowledgeJournalResult};
use uuid::Uuid;

use super::support::{file_memory, live_service, session, stored_drawer, LiveService, FACT_EVENT_MILLIS};

fn unit2_fact_fixture() -> (SelectedV2Session, Uuid, Uuid, Uuid, Uuid, Uuid) {
    let session = session();
    let service = live_service(&session);
    let seed = file_memory(&session, "source seed");
    let b = file_memory(&session, "source B");
    let a = Uuid::parse_str("abcdefab-cdef-4abc-8def-abcdefabcdef").unwrap();
    let mut drawer = stored_drawer(&session, seed);
    drawer.id = a.to_string();
    drawer.lineage_id = a;
    session.default.store.add_drawer(&drawer, FACT_EVENT_MILLIS).unwrap();
    let file_at = |subject: &str, source: Option<Uuid>, time| {
        match service.file_fact(V2FileFactRequest {
            subject: subject.to_owned(), predicate: "contains".to_owned(), object: "water".to_owned(),
            source_memory_id: source, event_time_millis: Some(time), estate_id: None,
        }).unwrap() {
            V2KnowledgeJournalResult::Fact(fact) => fact.fact_id,
            other => panic!("expected fact: {other:?}"),
        }
    };
    let b_fact = file_at("River", Some(b), FACT_EVENT_MILLIS - 1000);
    let a_fact = file_at("Lake", Some(a), FACT_EVENT_MILLIS);
    let lower_fact = file_at("lake", Some(a), FACT_EVENT_MILLIS + 1000);
    let sourceless = file_at("Sea", None, FACT_EVENT_MILLIS + 2000);
    (session, a, b_fact, a_fact, lower_fact, sourceless)
}

fn unit2_fact_search(service: &LiveService, source_id_exact: Option<String>, subject_exact: Option<&str>, limit: usize) -> Vec<Uuid> {
    let request = V2FactSearchRequest {
        canonical_query: None, query: None, subject: None, predicate: None, object: None,
        source_id_exact, subject_exact: subject_exact.map(str::to_owned), limit, estate_id: None, review_state: None,
    };
    match service.fact_search(request).unwrap() {
        V2KnowledgeJournalResult::Facts(facts) => facts.into_iter().map(|fact| fact.fact_id).collect(),
        other => panic!("expected facts: {other:?}"),
    }
}

#[test]
fn unit2_fact_source_selector_matches_only_exact_drawer() {
    let (session, a, _, a_fact, lower_fact, _) = unit2_fact_fixture();
    assert_eq!(unit2_fact_search(&live_service(&session), Some(a.to_string()), None, 50), vec![a_fact, lower_fact]);
}

#[test]
fn unit2_fact_source_selector_is_case_sensitive() {
    let (session, a, _, _, _, _) = unit2_fact_fixture();
    let uppercase = a.to_string().to_uppercase();
    assert_ne!(uppercase, a.to_string(), "fixture UUID must contain a hexadecimal letter");
    assert_eq!(unit2_fact_search(&live_service(&session), Some(uppercase), None, 50), Vec::<Uuid>::new());
}

#[test]
fn unit2_fact_empty_source_selects_sourceless() {
    let (session, _, _, _, _, sourceless) = unit2_fact_fixture();
    assert_eq!(unit2_fact_search(&live_service(&session), Some(String::new()), None, 50), vec![sourceless]);
}

#[test]
fn unit2_fact_subject_selector_is_case_sensitive() {
    let (session, _, _, a_fact, lower_fact, _) = unit2_fact_fixture();
    let service = live_service(&session);
    assert_eq!(unit2_fact_search(&service, None, Some("Lake"), 50), vec![a_fact]);
    assert_eq!(unit2_fact_search(&service, None, Some("lake"), 50), vec![lower_fact]);
}

#[test]
fn unit2_fact_selectors_are_combined() {
    let (session, a, _, a_fact, _, _) = unit2_fact_fixture();
    let service = live_service(&session);
    assert_eq!(unit2_fact_search(&service, Some(a.to_string()), Some("Lake"), 50), vec![a_fact]);
    assert_eq!(unit2_fact_search(&service, Some(a.to_string()), Some("River"), 50), Vec::<Uuid>::new());
}

#[test]
fn unit2_fact_source_selector_precedes_limit() {
    let (session, a, b_fact, a_fact, _, _) = unit2_fact_fixture();
    let service = live_service(&session);
    assert_eq!(unit2_fact_search(&service, None, None, 1), vec![b_fact]);
    assert_eq!(unit2_fact_search(&service, Some(a.to_string()), None, 1), vec![a_fact]);
}

#[test]
fn unit2_fact_public_decoder_rejects_internal_selector_and_defaults_to_none() {
    let decoded = V2FactSearchRequest::decode(&JsonValue::try_from(serde_json::json!({"query":"Lake"})).unwrap()).unwrap();
    assert_eq!(decoded.source_id_exact, None);
    assert_eq!(decoded.subject_exact, None);
    assert!(V2FactSearchRequest::decode(&JsonValue::try_from(serde_json::json!({"query":"Lake", "source_id_exact":"abc"})).unwrap()).is_err());
}
