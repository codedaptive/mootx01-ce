// codechi:test rit
//! Argument admission for the selected-signal request: what is admitted and
//! which combinations and bounds are rejected, with the path each names.

use serving_lib::JSONRPCErrorCode;
use serde_json::{json, Value};

use super::support::decode;

fn selector() -> Value {
    json!({"kind": "dense", "model": "ri", "scope": {"estate": true}})
}

fn assert_invalid(arguments: Value, path: &str) {
    let error = decode(arguments)
        .expect_err("selected-signal combination must be rejected")
        .into_jsonrpc_error();
    assert_eq!(error.code, JSONRPCErrorCode::INVALID_PARAMS);
    assert_eq!(
        error.data.expect("structured invalid argument")["path"],
        path
    );
}

#[test]
fn selected_signal_is_admitted() {
    decode(json!({"query": "background job recovery", "signal": selector(), "mode": "only"}))
        .expect("explicit RI selector must be admitted");
}

#[test]
fn legacy_preset_remains_admitted() {
    decode(json!({"query": "background job recovery", "preset": "balanced"}))
        .expect("legacy preset remains admitted");
}

#[test]
fn explicit_mode_is_required() {
    assert_invalid(json!({"query": "retry", "signal": selector()}), "$.mode");
    assert_invalid(
        json!({"query": "retry", "signal": selector(), "mode": "assisted"}),
        "$.mode",
    );
}

#[test]
fn selector_and_preset_are_mutually_exclusive() {
    assert_invalid(
        json!({
            "query": "retry", "signal": selector(), "mode": "only", "preset": "balanced"
        }),
        "$.preset",
    );
}

#[test]
fn selector_cannot_accompany_near() {
    assert_invalid(
        json!({
            "query": "retry", "signal": selector(), "mode": "only", "near": "source-id"
        }),
        "$.near",
    );
}

#[test]
fn scope_requires_exactly_one_selector() {
    assert_invalid(
        json!({
            "query": "retry", "mode": "only",
            "signal": {"kind": "dense", "model": "ri", "scope": {"estate": true, "wing": "Engineering"}}
        }),
        "$.signal.scope",
    );
}

#[test]
fn selected_bounds_are_rejected() {
    assert_invalid(json!({"query": "retry", "mode": "only"}), "$.mode");
    let base = json!({"query": "retry", "signal": selector(), "mode": "only"});
    for (key, value) in [
        ("query", json!("  ")),
        ("limit", json!(257)),
        ("frontier_k", json!(257)),
    ] {
        let mut arguments = base.clone();
        arguments[key] = value;
        assert_invalid(arguments, &format!("$.{key}"));
    }
}
