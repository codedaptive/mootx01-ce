// codechi:test rit
//! The session-state record is a private field, so the "refused before
//! the call is recorded" half of the frozen `memory` contract is held
//! here, in-crate. The integration half (estate bytes untouched, `view`
//! proceeds, live `delete` still works, mint tools refused) lives in
//! tests/frozen_posture_tests.rs.

use crate::dispatcher::Dispatcher;
use crate::estate_posture::EstatePosture;
use crate::estate_registry::EstateRegistry;
use serving_lib::JSONRPCRequest;

fn frozen_dispatcher() -> Dispatcher {
    // Enable the memory adapter so frozen-posture tests reach the
    // per-command gate. Without memory enabled the disabled-flag guard
    // fires first (correct behaviour), which would make frozen-posture
    // tests test the wrong path. Tests that need memory disabled call
    // with_memory_tool_enabled(false) themselves.
    Dispatcher::new(EstateRegistry::new_inmemory(), "ARIA_MCP_Rust", "test", "test-serial", None)
        .with_posture(EstatePosture::Frozen)
        .with_memory_tool_enabled(true)
}

fn call(dispatcher: &Dispatcher, tool: &str, arguments: serde_json::Value) -> serde_json::Value {
    let raw = serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": tool, "arguments": arguments }
    });
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(raw.clone()).unwrap()).expect("request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

#[test]
fn frozen_memory_mutating_commands_are_refused_before_the_session_records_them() {
    let frozen = frozen_dispatcher();
    for command in [Some("create"), Some("str_replace"), Some("insert"), Some("delete"), Some("rename"), Some("frobnicate"), None] {
        let mut arguments = serde_json::json!({"path": "/memories/frozen.txt", "file_text": "must not land"});
        if let Some(command) = command {
            arguments["command"] = serde_json::Value::String(command.to_owned());
        }
        let response = call(&frozen, "memory", arguments);
        assert_eq!(response["result"]["isError"], serde_json::json!(true), "memory {command:?} must be refused; got {response}");
        assert_eq!(
            response["result"]["content"][0]["text"].as_str().unwrap_or(""),
            EstatePosture::refusal_message_for_command("memory", command)
        );
    }
    assert_eq!(
        frozen.mode_session_state.snapshot().total_calls, 0,
        "a refused memory command must not be recorded in session state"
    );
    // Control: an admitted `memory view` through the same intercept must
    // increment total_calls to 1, proving the zero above is the refusal's
    // doing and that record_call is wired. A separate dispatcher is used so
    // the refusal loop's zero is not contaminated.
    let control = Dispatcher::new(EstateRegistry::new_inmemory(), "ARIA_MCP_Rust", "test", "test-serial", None)
        .with_posture(EstatePosture::Frozen)
        .with_memory_tool_enabled(true);
    let view = call(&control, "memory", serde_json::json!({"command": "view", "path": "/memories"}));
    assert_ne!(view["result"]["isError"], serde_json::json!(true), "memory view must be admitted under frozen; got {view}");
    assert_eq!(control.mode_session_state.snapshot().total_calls, 1,
        "an admitted memory command must be recorded in session state");
}

#[test]
fn frozen_disabled_memory_returns_disabled_text_not_frozen_refusal() {
    // Pins the guard order: disabled-flag runs before frozen per-command.
    // When the adapter is switched off, the tool does not exist for this
    // serve at all; returning a frozen classification would be wrong and
    // would reveal serve posture for a tool the caller should not see.
    let dispatcher = Dispatcher::new(
        EstateRegistry::new_inmemory(), "ARIA_MCP_Rust", "test", "test-serial", None,
    )
    .with_posture(EstatePosture::Frozen)
    .with_memory_tool_enabled(false);
    let response = call(
        &dispatcher,
        "memory",
        serde_json::json!({"command": "create", "path": "/memories/x.txt", "file_text": "x"}),
    );
    let text = response["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("");
    assert_eq!(
        text,
        "memory tool is disabled; run `mootx01 enable memory-tool` to activate it",
        "disabled memory must return disabled text; got {response}"
    );
    assert!(
        !text.contains("frozen"),
        "disabled memory must NOT return frozen refusal; got {text}"
    );
}

#[test]
fn v2_rejects_malformed_file_memory_arguments_before_the_session_records_it() {
    let dispatcher = frozen_dispatcher();
    let response = call(
        &dispatcher,
        "moot_file_memory",
        serde_json::json!({"teachme": true, "mode": "Recall=exact"}),
    );
    // ARIA_MCP_INTERFACE.md § 16.1: a missing `subject` argument is
    // invalidParams (-32602), not methodNotFound (-32601). The call passes
    // {"teachme": true, "mode": "Recall=exact"} with no `subject`, and
    // `moot_file_memory` is a live v2 name so the call reaches the
    // decoder, which rejects the malformed arguments with invalidParams.
    assert_eq!(response["error"]["code"], serde_json::json!(-32602));
    assert_eq!(
        dispatcher.mode_session_state.snapshot().total_calls,
        0,
        "a malformed call on a live v2 name must reject before v2 session handling",
    );
}

// MARK: - Record phase placement (v2 choke point)

/// A frozen-estate v2 MUTATION refusal returns before the record phase runs.
/// The session call counter must remain at zero.
///
/// `moot_file_memory` is a v2 mutation — the frozen guard fires inside the `if let Some(request)`
/// branch, above the chain build and record-phase invocation.  The session
/// counter must not advance.
///
/// This test fails if the chain build or `chain.run_ingress` is moved above
/// the `is_frozen()` guard in `tools_call` (the counter would advance to 1
/// on the refused call, because the record phase would have run before the
/// guard could reject the call).
#[test]
fn gate2_frozen_v2_mutation_refusal_leaves_session_counter_at_zero() {
    // Live estate, frozen posture — moot_file_memory is a mutation.
    let frozen = Dispatcher::new(
        EstateRegistry::new_inmemory(), "ARIA_MCP_Rust", "test", "test-serial", None,
    ).with_posture(EstatePosture::Frozen);

    let response = call(
        &frozen,
        "moot_file_memory",
        serde_json::json!({
            "content": "must not land",
            "subject": "gate2-frozen-test",
            "location": "gate2",
        }),
    );

    // The call must be refused with estate_frozen.
    assert_eq!(
        response["result"]["isError"],
        serde_json::json!(true),
        "frozen v2 mutation must return isError:true; got {response}"
    );
    assert_eq!(
        response["result"]["structuredContent"]["error"]["code"],
        serde_json::json!("estate_frozen"),
        "frozen v2 mutation must carry code estate_frozen; got {response}"
    );

    // The record-phase hook (record_call) must not have run.
    assert_eq!(
        frozen.mode_session_state.snapshot().total_calls,
        0,
        "frozen v2 mutation refusal must not advance the session counter"
    );
}
