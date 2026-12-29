// codechi:test rit
//! An unknown argument is the caller's `invalid_argument` on an open estate and
//! on the same estate closed: argument validation runs before the first estate read.

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_registry::EstateRegistry;
use serde_json::{json, Value};

use super::support::call_tool;

/// Asserts the caller's runner-stage refusal: a v2 refusal (not a JSON-RPC
/// error), code `invalid_argument`, the complete `message`, retryable false.
fn assert_invalid_argument(estate: &str, response: &Value, message: &str) {
    assert!(response.get("error").is_none(), "{estate} estate: expected a v2 refusal, not a JSON-RPC error: {response}");
    assert_eq!(response["result"]["isError"], true, "{estate} estate: {response}");
    let error = &response["result"]["structuredContent"]["error"];
    assert_eq!(error["code"], "invalid_argument", "{estate} estate: {response}");
    assert_eq!(error["message"], message, "{estate} estate: {response}");
    assert_eq!(error["retryable"], false, "{estate} estate: {response}");
}

/// Sends `arguments` to `tool` on a fresh open estate, then closes that estate
/// and sends them again. Both replies must be the same caller refusal: the
/// open reply is what the operation answers today, and the closed reply shows
/// the argument is checked before the first estate read.
fn assert_argument_refusal_open_then_closed(tool: &str, arguments: Value, message: &str) {
    let registry = EstateRegistry::new_inmemory_bare();
    let coord = std::sync::Arc::clone(&registry.default.coord);
    let handle = registry.default.handle;
    let dispatcher = Dispatcher::new(registry, "s197-argument-order", "test", "test", None);
    assert_invalid_argument("open", &call_tool(&dispatcher, tool, arguments.clone()), message);
    coord.lock().expect("coordinator").close(&handle).expect("close disposable estate");
    assert_invalid_argument("closed", &call_tool(&dispatcher, tool, arguments), message);
}

#[test]
fn precise_recall_unknown_composition_on_a_closed_estate_is_invalid_argument() {
    let mut names = neuron_kit::composition_grid::names();
    names.sort_unstable();
    assert_argument_refusal_open_then_closed(
        "moot_recall_precise",
        // `report_withheld` makes precise recall read the estate (the withheld
        // count), so the composition check is ordered against a real estate
        // read; without it the first read comes after the check.
        json!({
            "query": "anything",
            "composition": "no-such-composition",
            "report_withheld": true
        }),
        &format!("unknown composition 'no-such-composition'; valid names: {}", names.join(", ")),
    );
}

#[test]
fn temporal_recall_unknown_window_on_a_closed_estate_is_invalid_argument() {
    assert_argument_refusal_open_then_closed(
        "moot_recall_temporal",
        json!({"query": "anything", "window": "no-such-window"}),
        "Unknown temporal window or grab selector.",
    );
}

#[test]
fn shaped_recall_unknown_preset_on_a_closed_estate_is_invalid_argument() {
    let mut names: Vec<&str> = genius_locus_kit::recall::RecallShape::PRESET_NAMES
        .iter()
        .chain(cognition_kit::shaped_recall::ASSISTED_PRESET_NAMES.iter())
        .copied()
        .collect();
    names.sort_unstable();
    names.dedup();
    assert_argument_refusal_open_then_closed(
        "moot_recall_shaped",
        json!({"query": "anything", "preset": "no-such-preset"}),
        &format!("unknown preset 'no-such-preset'; valid presets: {}", names.join(", ")),
    );
}

#[test]
fn distilled_recall_unknown_compression_on_a_closed_estate_is_invalid_argument() {
    assert_argument_refusal_open_then_closed(
        "moot_recall_distilled",
        json!({"query": "anything", "compression": "no-such-compression"}),
        "Unknown compression strategy.",
    );
}

#[test]
fn walk_recall_unknown_filter_on_a_closed_estate_is_invalid_argument() {
    assert_argument_refusal_open_then_closed(
        "moot_recall_walk",
        json!({"query": "anything", "filter": "no-such-filter"}),
        "Unknown filter 'no-such-filter'.",
    );
}
