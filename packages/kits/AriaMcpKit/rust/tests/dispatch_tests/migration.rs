// codechi:test rit
//! Recipe tools: run_migration and confirm_migration success and error paths.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::{content_text, is_tool_error};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};

// ---------------------------------------------------------------------------
// 11. Recipe tools — success + error paths
// ---------------------------------------------------------------------------

/// Run the selected-v2 migration contract and return its winner branch id.
fn run_migration_for_confirm(session: &SelectedV2Session) -> String {
    let mut a: BTreeMap<String, JsonValue> = BTreeMap::new();
    a.insert("corpusName".into(), JsonValue::try_from(serde_json::json!("test-corpus")).unwrap());
    a.insert(
        "entries".into(),
        JsonValue::try_from(serde_json::json!([
            { "id": "e1", "content": "content one" },
            { "id": "e2", "content": "content two" }
        ])).unwrap(),
    );
    a.insert(
        "plans".into(),
        JsonValue::try_from(serde_json::json!([{
            "name": "plan-alpha",
            "room": "test-room",
            // "000" is the canonical unclassified-sentinel UDC code (UDC root).
            // The seam classifies migration corpus entries on capture.
            "latticeCode": "000",
            "embeddingModelID": "test-model"
        }])).unwrap(),
    );
    let result = session.call("moot_migration_run", &a)
        .expect("moot_migration_run must succeed");
    assert!(is_success(&result), "run must succeed; got: {result:?}");
    assert!(selected_data(&result)["rankings"].is_array(), "run must project typed rankings: {result:?}");
    selected_data(&result)["winner_branch_id"].as_str()
        .expect("the selected migration run must return the winning branch id")
        .to_owned()
}

#[test]
fn run_migration_happy_path_returns_rankings() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let winner_bid = run_migration_for_confirm(&session);
    assert!(!winner_bid.is_empty(), "winner branch id must be present");
}

#[test]
fn confirm_migration_success_end_to_end() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let winner_bid = run_migration_for_confirm(&session);

    let mut a: BTreeMap<String, JsonValue> = BTreeMap::new();
    a.insert("winner_branch_id".into(), JsonValue::try_from(serde_json::json!(winner_bid)).unwrap());
    a.insert("discard_branch_ids".into(), JsonValue::try_from(serde_json::json!([])).unwrap());

    let result = session.call("moot_migration_confirm", &a)
        .expect("moot_migration_confirm must not throw");
    assert!(is_success(&result), "confirm must succeed; got: {result:?}");
    assert_eq!(selected_data(&result)["status"], "promoted", "{result:?}");
    assert_eq!(selected_data(&result), &serde_json::json!({"status": "promoted", "discard_outcomes": []}));
    assert_eq!(content_text(&result), "moot_migration_confirm completed.");
}

/// V-d. A request with no winner and no non-empty discard list is refused at the
/// discard list. The absent list and the empty list take the same path, and the
/// data carries the code, the path and the message the contract fixes.
#[test]
fn confirm_migration_without_winner_or_discards_returns_invalid_params() {
    const MESSAGE: &str = "Argument 'discard_branch_ids' must be a non-empty array of UUIDs when 'winner_branch_id' is omitted.";
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let requests: Vec<BTreeMap<String, JsonValue>> = vec![
        args![],
        args!["discard_branch_ids" => serde_json::json!([])],
    ];
    for arguments in &requests {
        let err = session.call("moot_migration_confirm", arguments)
            .expect_err("a request with no winner and no discards must produce a transport fault");
        assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
        assert_eq!(err.message, MESSAGE);
        let data = err.data.as_ref().expect("invalid params carry structured data");
        assert_eq!(data["code"], "invalid_argument", "{data:?}");
        assert_eq!(data["path"], "$.discard_branch_ids", "{data:?}");
        assert_eq!(data["message"], MESSAGE, "{data:?}");
    }
}

/// An empty plan is refused by the recipe (insufficient branches). The refusal
/// is the typed `orchestration_unavailable` envelope with its fixed message, and
/// the recipe's own error text never reaches the wire.
#[test]
fn run_migration_empty_plan_is_orchestration_unavailable() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_migration_run",
        &args![
            "corpusName" => "catalog-exercise",
            "entries" => serde_json::Value::Array(vec![]),
            "plans" => serde_json::Value::Array(vec![])
        ],
    ).expect("an empty plan is an operational refusal, not a transport fault");
    assert!(is_tool_error(&result), "{result:?}");
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], "orchestration_unavailable", "{result:?}");
    assert_eq!(error["message"], "The selected typed orchestration operation is unavailable.", "{result:?}");
    assert_eq!(error["retryable"], serde_json::json!(true), "{result:?}");
}

/// An unknown branch id is refused with the same typed envelope.
#[test]
fn confirm_migration_unknown_branch_is_orchestration_unavailable() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_migration_confirm",
        &args!["winner_branch_id" => "00000000-0000-0000-0000-000000000000"],
    ).expect("an unknown branch is an operational refusal, not a transport fault");
    assert!(is_tool_error(&result), "{result:?}");
    let error = &result["structuredContent"]["error"];
    assert_eq!(error["code"], "orchestration_unavailable", "{result:?}");
    assert_eq!(error["message"], "The selected typed orchestration operation is unavailable.", "{result:?}");
    assert_eq!(error["retryable"], serde_json::json!(true), "{result:?}");
}
