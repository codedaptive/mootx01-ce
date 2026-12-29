// codechi:test rit
//! `moot_recall_scoped` on the selected v2 dispatcher: the argument grammar
//! (cue and query both required, unknown keys refused) and the reply shape
//! (the canonical S1 rows under the operation's own tool name).

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serving_lib::JSONRPCRequest;

fn call(dispatcher: &Dispatcher, name: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })).unwrap())
    .expect("test request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

fn v2_dispatcher() -> Dispatcher {
    Dispatcher::new(
        EstateRegistry::new_inmemory(),
        "ARIA_MCP_Rust",
        "test",
        "test-serial",
        None,
    )
}

#[test]
fn cue_and_query_are_both_required_and_unknown_keys_are_refused() {
    let dispatcher = v2_dispatcher();
    for arguments in [
        serde_json::json!({"query": "aunt email"}),
        serde_json::json!({"cue": "Bruno Petrov"}),
        serde_json::json!({"cue": "Bruno Petrov", "query": "aunt email", "depth": 3}),
        serde_json::json!({"cue": "", "query": "aunt email"}),
    ] {
        let response = call(&dispatcher, "moot_recall_scoped", arguments.clone());
        let is_error = response["result"]["isError"].as_bool().unwrap_or(false);
        let has_error = response.get("error").is_some();
        assert!(is_error || has_error, "refused: {arguments} → {response}");
    }
}

#[test]
fn a_well_formed_call_answers_on_the_ranked_surface_under_its_own_name() {
    let dispatcher = v2_dispatcher();
    let filed = call(&dispatcher, "moot_file_memory", serde_json::json!({
        "content": "Bruno Petrov said the aunt email address is aunt@example.com",
        "subject": "Bruno Petrov aunt email",
        "location": "family"
    }));
    assert_eq!(filed["result"]["isError"], false, "{filed}");
    let response = call(&dispatcher, "moot_recall_scoped", serde_json::json!({
        "cue": "Bruno Petrov", "query": "aunt email address", "limit": 5
    }));
    assert_eq!(response["result"]["isError"], false, "{response}");
    let structured = &response["result"]["structuredContent"];
    assert_eq!(structured["tool"], "moot_recall_scoped");
    assert!(structured.get("error").is_none());
    let rows = structured["data"]["results"].as_array().expect("results array");
    for row in rows {
        assert!(row["id"].is_string());
        let source = row["retrievalSource"].as_str().unwrap_or("");
        assert!(source == "hit" || source == "fact" || source == "fact-match" || source == "tunnel", "every row says how it entered the scope: {row}");
    }
    let text = response["result"]["content"][0]["text"].as_str().unwrap_or("");
    assert!(text.contains("scoped recall"), "the count line names the operation; got: {text}");
}
