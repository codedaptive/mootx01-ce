// codechi:test rit
//! Contract 2.0.0 C17 through the shipped dispatch path: fact rows carry
//! `provisional`, `moot_fact_search` filters on it, and `moot_review_fact`
//! accepts (clears it, audit verb `mutate`, reason `accepted`) or declines
//! (retires through the retire path, reason `declined: <note>`) a provisional
//! fact and refuses any other.

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serving_lib::JSONRPCRequest;
use locus_kit::kg_fact::KGFact;
use std::collections::BTreeMap;

fn call(dispatcher: &Dispatcher, tool: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": tool, "arguments": arguments }
    })).unwrap()).expect("test JSONRPC request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

fn data(result: &serde_json::Value) -> &serde_json::Value {
    &result["result"]["structuredContent"]["data"]
}

/// The structured refusal code, or `invalid_argument` for a JSON-RPC
/// invalid-params error raised by the decoder before dispatch.
fn refusal_code(result: &serde_json::Value) -> Option<String> {
    if result["error"]["code"] == serde_json::json!(-32602) { return Some("invalid_argument".into()); }
    result["result"]["structuredContent"]["error"]["code"].as_str().map(str::to_owned)
}

/// A dispatcher over a bare in-memory estate holding one manual fact and two
/// provisional extracted facts, with the store kept for audit reads.
fn seeded() -> (Dispatcher, std::sync::Arc<dyn locus_kit::drawer_store::DrawerStore>, String, String, String) {
    let mut registry = EstateRegistry::new_inmemory_bare();
    registry.server_identity = "aria-mcp-server".to_owned();
    let store = registry.default.store.clone();
    let mut ids = Vec::new();
    for (predicate, provisional) in [("lives_in", false), ("age", true), ("works_at", true)] {
        let id = uuid::Uuid::new_v4().to_string();
        let mut fact = KGFact::new(id.clone(), "Maya".into(), predicate.into(), "x".into(), String::new(), 1_700_000_000_000);
        if provisional { fact.operational_bitmap = KGFact::PROVISIONAL_MASK; }
        store.add_kg_fact(&fact).unwrap();
        ids.push(id);
    }
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);
    (dispatcher, store, ids[0].clone(), ids[1].clone(), ids[2].clone())
}

fn search(dispatcher: &Dispatcher, arguments: serde_json::Value) -> BTreeMap<String, bool> {
    let result = call(dispatcher, "moot_fact_search", arguments);
    data(&result)["facts"].as_array().unwrap_or(&vec![]).iter()
        .map(|row| (row["fact_id"].as_str().unwrap().to_owned(), row["provisional"].as_bool().expect("provisional on every row")))
        .collect()
}

#[test]
fn every_fact_row_carries_provisional_and_the_filter_selects_provisional_or_accepted_facts() {
    let (dispatcher, _, manual, first, second) = seeded();
    assert_eq!(search(&dispatcher, serde_json::json!({})),
        BTreeMap::from([(manual.clone(), false), (first.clone(), true), (second.clone(), true)]));
    assert_eq!(search(&dispatcher, serde_json::json!({"filter": "provisional"})),
        BTreeMap::from([(first, true), (second, true)]));
    assert_eq!(search(&dispatcher, serde_json::json!({"filter": "accepted"})), BTreeMap::from([(manual, false)]));
    let refused = call(&dispatcher, "moot_fact_search", serde_json::json!({"filter": "userConfirmed"}));
    assert_eq!(refusal_code(&refused).as_deref(), Some("invalid_argument"), "{refused}");
}

#[test]
fn accept_clears_provisional_and_records_the_accept_decline_retires_with_the_note() {
    let (dispatcher, store, manual, first, second) = seeded();
    let accepted = call(&dispatcher, "moot_review_fact", serde_json::json!({"fact_id": first, "decision": "accept"}));
    // The reply names neither the fact nor the decision: both are the caller's (R-370).
    assert_eq!(data(&accepted), &serde_json::json!({}), "{accepted}");
    assert_eq!(accepted["result"]["content"][0]["text"], "Accepted fact.", "{accepted}");
    let events = store.audit_events_for_row(&first).unwrap();
    let event = events.last().unwrap();
    assert_eq!((event.verb.as_str(), event.reason.as_deref(), event.actor.as_str()), ("mutate", Some("accepted"), "aria-mcp-server"));

    let declined = call(&dispatcher, "moot_review_fact",
        serde_json::json!({"fact_id": second, "decision": "decline", "note": "wrong employer"}));
    assert_eq!(data(&declined), &serde_json::json!({}), "{declined}");
    assert_eq!(declined["result"]["content"][0]["text"], "Declined and retired fact.", "{declined}");
    let events = store.audit_events_for_row(&second).unwrap();
    let event = events.last().unwrap();
    assert_eq!((event.verb.as_str(), event.reason.as_deref()), ("retract", Some("declined: wrong employer")));
    assert_eq!(search(&dispatcher, serde_json::json!({})), BTreeMap::from([(manual, false), (first, false)]));
}

#[test]
fn a_fact_that_is_not_provisional_an_unknown_fact_and_a_bad_decision_are_refused() {
    let (dispatcher, _, manual, _, _) = seeded();
    for decision in ["accept", "decline"] {
        let refused = call(&dispatcher, "moot_review_fact", serde_json::json!({"fact_id": manual, "decision": decision}));
        assert_eq!(refusal_code(&refused).as_deref(), Some("fact_not_provisional"), "{refused}");
    }
    let unknown = call(&dispatcher, "moot_review_fact",
        serde_json::json!({"fact_id": uuid::Uuid::new_v4().to_string(), "decision": "accept"}));
    assert_eq!(refusal_code(&unknown).as_deref(), Some("invalid_argument"), "{unknown}");
    let bad = call(&dispatcher, "moot_review_fact", serde_json::json!({"fact_id": manual, "decision": "reject"}));
    assert_eq!(refusal_code(&bad).as_deref(), Some("invalid_argument"), "{bad}");
    assert_eq!(search(&dispatcher, serde_json::json!({}))[&manual], false);
}
