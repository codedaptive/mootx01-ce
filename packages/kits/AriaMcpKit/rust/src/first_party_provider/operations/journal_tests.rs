// codechi:test rit
use locus_kit::kg_fact::KGFact;
use serde_json::Map;
use super::{journal::run, super::call_test_support::with_call};

#[test]
fn file_fact_records_provider_as_adder() {
    with_call("moot_file_fact", |call| {
        let arguments = serde_json::json!({
            "subject": "Paris",
            "predicate": "is_capital_of",
            "object": "France"
        });
        let result = run(call, arguments.as_object().unwrap().clone()).unwrap();
        assert_eq!(result["isError"], false, "{result:?}");

        let estate = &call.host.registry.default;
        let stored = estate.coord.lock().unwrap().recall_kg_facts(&estate.handle).unwrap();
        assert_eq!(stored.len(), 1);
        assert_eq!(stored[0].added_by, "FirstPartyProvider");
    });
}

#[test]
fn first_party_fact_writer_is_provider_retire() {
    with_call("moot_retire_fact", |call| {
        let file_call = super::super::call::Call {
            name: "moot_file_fact", meta: call.meta.clone(), ..*call
        };
        let filed = run(&file_call, serde_json::json!({
            "subject": "Paris", "predicate": "is_capital_of", "object": "France"
        }).as_object().unwrap().clone()).unwrap();
        assert_eq!(filed["isError"], false, "{filed:?}");
        let fact_id = filed["structuredContent"]["data"]["fact_id"].as_str().unwrap();
        let retired = run(call, serde_json::json!({"fact_id": fact_id})
            .as_object().unwrap().clone()).unwrap();
        assert_eq!(retired["isError"], false, "{retired:?}");
        let events = call.host.registry.default.store.audit_events_for_row(fact_id).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].actor, "FirstPartyProvider");
    });
}

fn review_fact_records_provider(mut arguments: serde_json::Value, expected_reason: &str) {
    with_call("moot_review_fact", |call| {
        let fact_id = uuid::Uuid::new_v4().to_string();
        let mut fact = KGFact::new(fact_id.clone(), "Maya".into(), "works_at".into(),
            "x".into(), String::new(), 1_700_000_000_000);
        fact.operational_bitmap = KGFact::PROVISIONAL_MASK;
        let store = &call.host.registry.default.store;
        store.add_kg_fact(&fact).unwrap();
        arguments["fact_id"] = serde_json::json!(fact_id);
        let result = run(call, arguments.as_object().unwrap().clone()).unwrap();
        assert_eq!(result["isError"], false, "{result:?}");
        let events = store.audit_events_for_row(&fact_id).unwrap();
        let event = events.last().unwrap();
        assert_eq!(event.actor, "FirstPartyProvider");
        assert_eq!(event.reason.as_deref(), Some(expected_reason));
    });
}

#[test]
fn first_party_fact_writer_is_provider_accept() {
    review_fact_records_provider(serde_json::json!({"decision": "accept"}), "accepted");
}

#[test]
fn first_party_fact_writer_is_provider_decline() {
    review_fact_records_provider(
        serde_json::json!({"decision": "decline", "note": "wrong employer"}),
        "declined: wrong employer",
    );
}

#[test]
fn file_fact_requires_a_subject_before_execution() {
    with_call("moot_file_fact", |call| {
        assert_eq!(run(call, Map::new()), Err("Missing required argument 'subject'.".to_owned()));
    });
}
