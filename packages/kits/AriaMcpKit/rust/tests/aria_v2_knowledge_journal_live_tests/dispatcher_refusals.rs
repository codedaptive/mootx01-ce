// codechi:test rit
use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use uuid::Uuid;

use super::support::{args, file_memory, hide};

fn assert_refusal(result: &serde_json::Value, code: &str, message: &str) {
    assert_eq!(result["isError"], true, "must be refused: {result}");
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], code, "refusal code: {result}");
    assert_eq!(error["message"], message, "refusal message: {result}");
    assert_eq!(error["retryable"], false, "refusal retryable: {result}");
}

/// The refusal matrix through the real dispatcher: a hidden fact, an
/// unavailable source and a foreign estate, each with its wire code, message
/// and retryability (INTERFACE § Knowledge and journal refusals).
#[test]
fn knowledge_journal_refusals_through_the_dispatcher() {
    let mut registry = EstateRegistry::new_inmemory_bare();
    let other = registry.register_inmemory("owner-two").to_string();
    let session = SelectedV2Session::new(registry);
    let source = file_memory(&session, "Katherine Johnson source memory");
    let filed = session.call("moot_file_fact", &args![
        "subject" => "KatherineJohnson", "predicate" => "computed", "object" => "trajectories",
        "source_memory_id" => source.to_string(),
    ]).expect("file_fact must dispatch");
    assert_eq!(filed["isError"], false, "setup: file_fact must succeed: {filed}");
    let fact_id = filed["structuredContent"]["data"]["fact_id"].as_str().expect("fact_id").to_owned();

    // Hidden fact: its source is above the ceiling.
    hide(&session, source);
    let hidden = session.call("moot_retire_fact", &args!["fact_id" => fact_id.as_str()])
        .expect("retire_fact must dispatch");
    assert_refusal(&hidden, "invalid_argument", "The target fact is not available to this caller.");

    // Unavailable source: no memory has this id; nothing is filed.
    let missing = Uuid::new_v4().to_string();
    let unavailable = session.call("moot_file_fact", &args![
        "subject" => "NobodyAtAll", "predicate" => "cites", "object" => "nothing", "source_memory_id" => missing.as_str(),
    ]).expect("file_fact must dispatch");
    assert_refusal(&unavailable, "source_unavailable", "The supplied source memory is not available to this caller.");
    let facts = session.coord.lock().expect("coordinator lock")
        .recall_kg_fact_timeline(&session.default.handle, Some("NobodyAtAll")).expect("recall_kg_fact_timeline");
    assert!(facts.is_empty(), "an unavailable source files nothing: {facts:?}");

    // Foreign estate on a write: the not-available message.
    let foreign_write = session.call("moot_retire_fact", &args!["fact_id" => fact_id.as_str(), "estate_id" => other.as_str()])
        .expect("retire_fact must dispatch");
    assert_refusal(&foreign_write, "invalid_argument", "The requested estate is not available to this caller.");

    // Foreign estate on a fact read: the unavailable message.
    let foreign_read = session.call("moot_fact_search", &args!["query" => "KatherineJohnson", "estate_id" => other.as_str()])
        .expect("fact_search must dispatch");
    assert_refusal(&foreign_read, "invalid_argument", "The requested estate is unavailable.");
}
