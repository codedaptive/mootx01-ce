// codechi:test rit
//! The door argument on moot_memory_search.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success};
use super::support::file_one_memory;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};

// ---------------------------------------------------------------------------
// Front-door family — `door` argument on moot_memory_search
// ---------------------------------------------------------------------------
//
// The `door` argument is an adjective on the recall verb (ARIA grammar).
// Precedence: explicit door arg > explicit scoring arg > DoorManifest
// (provisioned) > MatrixAware.
//
// Tests:
//   A. Unknown door string → INVALID_PARAMS (fail-closed).
//   B. Reserved names "hedge"/"thorough" are not doors → INVALID_PARAMS at decode.
//   C. door="guess" with no DoorManifest → falls back to MatrixAware, succeeds.
//   D. Known door rawValues (rrf, matrixAware, raw) succeed.
//   E. door overrides scoring when both present (no error on valid combination).

// A. Unknown door fails closed.
#[test]
fn memory_search_unknown_door_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "unknown-door-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let err = session.call(
        "moot_memory_search",
        &args!["query" => "unknown-door-test", "door" => "teleporter"],
    )
    .expect_err("unknown door must produce a transport fault");
    assert_eq!(
        err.code,
        JSONRPCErrorCode::INVALID_PARAMS,
        "unknown door must be INVALID_PARAMS; got code {}",
        err.code
    );
}

// B. Reserved name "hedge" is not a valid door: refused at decode as unknown.
#[test]
fn memory_search_reserved_door_hedge_returns_invalid_params() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());

    let err = session.call(
        "moot_memory_search",
        &args!["query" => "hedge-test", "door" => "hedge"],
    )
    .expect_err("reserved door 'hedge' must produce a transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

// B. Reserved name "thorough" is not a valid door: refused at decode as unknown.
#[test]
fn memory_search_reserved_door_thorough_returns_invalid_params() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());

    let err = session.call(
        "moot_memory_search",
        &args!["query" => "thorough-test", "door" => "thorough"],
    )
    .expect_err("reserved door 'thorough' must produce a transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

// B. Null door is explicitly rejected.
#[test]
fn memory_search_null_door_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let mut args = args!["query" => "null-door-test"];
    args.insert("door".to_string(), JsonValue::Null);

    let session = SelectedV2Session::new(registry);
    let err = session.call(
        "moot_memory_search",
        &args,
    )
    .expect_err("door:null must produce a transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

// C. door="guess" with no DoorManifest provisioned → falls back to MatrixAware.
#[test]
fn memory_search_door_guess_with_no_config_falls_back_to_matrix_aware() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "door-guess-no-config-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    // No DoorManifest has been provisioned — coordinator returns Default
    // (MatrixAware). The call must succeed, not error.
    let result = session.call(
        "moot_memory_search",
        &args!["query" => "door-guess-no-config-test", "door" => "guess"],
    )
    .expect("door=guess with no config must not throw");
    assert!(
        is_success(&result),
        "door=guess with no provisioned config must succeed (fallback to MatrixAware); got: {result:?}"
    );
}

// door="guess" with a provisioned DoorManifest(scoring: .rrf) routes
// through the manifest-scoring path — the per-corpus static config tier.
#[test]
fn memory_search_door_guess_with_provisioned_config_uses_manifest_scoring() {
    use genius_locus_kit::coordinator::DoorManifest;
    use genius_locus_kit::recall::GLKRecallScoring;

    let registry = EstateRegistry::new_inmemory();
    // Provision DoorManifest { scoring: Rrf } so door="guess" reads it.
    {
        let coord = registry.coord.lock().unwrap();
        let manifest = DoorManifest { scoring: GLKRecallScoring::Rrf };
        coord
            .provision_door_config(&registry.default.handle, &manifest)
            .expect("provision_door_config must succeed on in-memory estate");
    }
    file_one_memory(&registry, "door-guess-provisioned-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    // door="guess" reads the provisioned manifest (scoring=rrf) and routes
    // through it. The call must succeed — the provisioned config must reach
    // the recall pipeline.
    let result = session.call(
        "moot_memory_search",
        &args!["query" => "door-guess-provisioned-test", "door" => "guess"],
    )
    .expect("door=guess with DoorManifest{scoring:rrf} must not throw");
    assert!(
        is_success(&result),
        "door=guess with provisioned DoorManifest(scoring:rrf) must succeed; got: {result:?}"
    );
}

// D. Known door rawValues succeed end-to-end.
#[test]
fn memory_search_door_rrf_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "door-rrf-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "door-rrf-test", "door" => "rrf"],
    )
    .expect("door=rrf must not throw");
    assert!(is_success(&result), "door=rrf must succeed; got: {result:?}");
}

#[test]
fn memory_search_door_matrix_aware_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "door-matrixAware-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "door-matrixAware-test", "door" => "matrixAware"],
    )
    .expect("door=matrixAware must not throw");
    assert!(is_success(&result), "door=matrixAware must succeed; got: {result:?}");
}

#[test]
fn memory_search_door_raw_succeeds() {
    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "door-raw-test content", "lab/notes");
    let session = SelectedV2Session::new(registry);

    let result = session.call(
        "moot_memory_search",
        &args!["query" => "door-raw-test", "door" => "raw"],
    )
    .expect("door=raw must not throw");
    assert!(is_success(&result), "door=raw must succeed; got: {result:?}");
}

// E. door overrides scoring when both are present — discriminating assertion.
//
// When door=rrf and scoring=matrixAware are both present, the door arg wins.
// rrf on unionBest mode has no distinct equal-weight RRF fusion and records
// "unionBest.rrf" in degraded_stages. matrixAware on unionBest runs the full
// matrix pipeline with no degradation. The response text therefore differs:
//   door wins (rrf)   → the `retrieval: degraded` control line (unionBest.rrf stage)
//   scoring wins (matrixAware) → no degradation line
// This discriminating assertion proves which path ran — not just that the
// call succeeded.
//
// The search is driven through the selected v2 Dispatcher.
#[test]
fn memory_search_door_overrides_scoring_when_both_present() {
    use aria_mcp::dispatcher::Dispatcher;
    use serving_lib::JSONRPCRequest;
    use serde_json::json;

    let registry = EstateRegistry::new_inmemory();
    file_one_memory(&registry, "door-overrides-scoring-test content", "lab/notes");

    // Move registry into the v2 Dispatcher after seeding.
    let dispatcher = Dispatcher::new(registry, "test", "test", "test", None);
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {
            "name": "moot_memory_search",
            "arguments": {
                "query": "door-overrides-scoring-test",
                "door": "rrf",
                "scoring": "matrixAware"
            }
        }
    })).unwrap()).expect("request decode must succeed");
    let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("response serialize must succeed");

    // Response shape from Dispatcher: {"jsonrpc":"2.0","id":1,"result":{...}}
    assert!(
        response["result"]["isError"] == json!(false),
        "door takes precedence over scoring; must succeed; got: {response:?}"
    );
    // Discriminating assertion: the `retrieval: degraded` control line proves
    // door=rrf won over scoring=matrixAware (unionBest.rrf is the recorded
    // stage). If scoring won instead, the matrixAware full-pipeline path
    // would record no scoring fallback and render no degradation line.
    let text = response["result"]["content"][0]["text"].as_str().unwrap_or("");
    assert!(
        text.contains("retrieval: degraded — unionBest.rrf"),
        "door=rrf must win over scoring=matrixAware — response must show degraded \
         retrieval naming the unionBest.rrf stage; text: {text}"
    );
}
