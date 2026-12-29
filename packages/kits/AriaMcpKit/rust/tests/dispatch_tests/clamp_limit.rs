// codechi:test rit
//! clamp_limit boundary guards and negative or zero limits on the recall tools.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::args;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};

// ---------------------------------------------------------------------------
// Security hardening — limit clamping and boundary guards
// ---------------------------------------------------------------------------

/// `clamp_limit` with `None` returns the default.
#[test]
fn clamp_limit_none_returns_default() {
    let result = aria_mcp::dispatch::clamp_limit(None, "limit", 20, 500);
    assert_eq!(result.unwrap(), 20);
}

/// `clamp_limit` with a value within the ceiling passes through unchanged.
#[test]
fn clamp_limit_within_ceiling_passes_through() {
    let result = aria_mcp::dispatch::clamp_limit(Some(42), "limit", 20, 500);
    assert_eq!(result.unwrap(), 42);
}

/// `clamp_limit` with a negative value returns invalidParams.
#[test]
fn clamp_limit_negative_returns_invalid_params() {
    let err = aria_mcp::dispatch::clamp_limit(Some(-1), "limit", 20, 500).unwrap_err();
    assert_eq!(err.code, serving_lib::JSONRPCErrorCode::INVALID_PARAMS);
    assert!(err.message.contains("limit"), "error must name the argument");
    assert!(err.message.contains("-1"), "error must echo the bad value");
}

/// `clamp_limit` with zero returns invalidParams.
#[test]
fn clamp_limit_zero_returns_invalid_params() {
    let err = aria_mcp::dispatch::clamp_limit(Some(0), "k", 5, 500).unwrap_err();
    assert_eq!(err.code, serving_lib::JSONRPCErrorCode::INVALID_PARAMS);
}

/// `clamp_limit` with a value at exactly the ceiling returns the ceiling.
#[test]
fn clamp_limit_at_ceiling_returns_ceiling() {
    let result = aria_mcp::dispatch::clamp_limit(Some(500), "limit", 20, 500);
    assert_eq!(result.unwrap(), 500);
}

/// `clamp_limit` with a value above the ceiling is clamped down silently.
#[test]
fn clamp_limit_over_ceiling_clamped_to_ceiling() {
    let result = aria_mcp::dispatch::clamp_limit(Some(1_000_000), "limit", 20, 500);
    assert_eq!(result.unwrap(), 500);
}

/// `clamp_limit` with a custom ceiling is honored.
#[test]
fn clamp_limit_custom_ceiling_honored() {
    let result = aria_mcp::dispatch::clamp_limit(Some(200_000), "walkLength", 10_000, 100_000);
    assert_eq!(result.unwrap(), 100_000);
}

/// `moot_memory_search` with a negative `limit` returns invalidParams.
#[test]
fn memory_search_negative_limit_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);

    let err = session.call(
        "moot_memory_search",
        &args!["query" => "test", "limit" => -1_i64],
    ).unwrap_err();
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

/// `moot_recall_precise` with a negative `limit` returns invalidParams.
#[test]
fn precise_recall_negative_limit_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);

    let err = session.call(
        "moot_recall_precise",
        &args!["query" => "test", "limit" => -1_i64],
    ).unwrap_err();
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

/// `moot_recall_shaped` with a negative `limit` returns invalidParams.
#[test]
fn shaped_recall_negative_limit_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);

    let err = session.call(
        "moot_recall_shaped",
        &args!["query" => "test", "limit" => -1_i64],
    ).unwrap_err();
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

/// `moot_recall_distilled` with zero `limit` returns invalidParams.
/// ack: "recall_distilled/v2" is required to pass the ACK gate so the call
/// reaches the limit-validation guard.
#[test]
fn distilled_recall_zero_limit_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);

    let err = session.call(
        "moot_recall_distilled",
        &args!["query" => "test", "limit" => 0_i64, "ack" => "recall_distilled/v2"],
    ).unwrap_err();
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}
