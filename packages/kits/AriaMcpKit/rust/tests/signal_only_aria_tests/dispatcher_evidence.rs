// codechi:test rit
//! Native RI through the public Dispatcher: selected source evidence, the
//! compact text line, and the recall refusal code when the lower fails.

use std::collections::HashSet;

use aria_mcp::dispatcher::Dispatcher;
use serde_json::{json, Value};

use super::support::{arguments, assert_receipt, call_tool, seed, seed_with_source};

const MULTILINE_EVIDENCE: &str = "Retry policies keep background jobs recoverable after a service restart. The scheduler records each failed attempt and preserves its original payload.\nOperators can inspect the complete history before resuming a job; no sentence in this memory should be removed from source evidence.\nThe final recovery step verifies completion with the original request identifier.";

fn call(dispatcher: &Dispatcher, arguments: Value) -> Value {
    call_tool(dispatcher, "moot_recall_shaped", arguments)
}

fn assert_selected_compact_text(response: &Value, count: usize) {
    let text = response["result"]["content"][0]["text"].as_str().expect("compact text");
    let expected = format!("Returned {count} selected signal result(s).");
    let tail = text.strip_prefix(&expected).unwrap_or_else(|| panic!(
        "selected signal compact text must identify the operation and count; got {text:?}"
    ));
    // The full Dispatcher may append its existing empty-result coaching hint.
    // The operation's own text must still be the exact selected-signal line.
    assert!(tail.is_empty() || (count == 0 && tail.starts_with("\nhint: ")),
        "unexpected compact text after selected count: {tail:?}");
}

#[test]
fn native_ri_through_public_dispatcher_emits_selected_source_evidence() {
    let seed = seed();
    let args = arguments(&seed, None, Some("Engineering"));
    let allowed: HashSet<_> = seed
        .fixture
        .sources
        .iter()
        .filter(|source| source.wing == "Engineering")
        .map(|source| seed.ids[&source.key].clone())
        .collect();
    let dispatcher = Dispatcher::new(seed.registry, "p01", "test", "test", None);
    let response = call(&dispatcher, args);
    assert_eq!(response["result"]["isError"], false, "{response}");
    let data = &response["result"]["structuredContent"]["data"];
    assert_receipt(data, &seed.fixture.model);
    let items = data["items"].as_array().expect("selected source items");
    assert!(
        !items.is_empty(),
        "real trained RI must return source evidence"
    );
    assert_selected_compact_text(&response, items.len());
    for row in items {
        let id = row["id"].as_str().expect("source id");
        assert!(allowed.contains(id), "unauthorized source {id}");
        assert_eq!(
            row["bestSpan"].as_str(),
            Some(seed.bodies[id].as_str()),
            "keep the existing privacy-projected source evidence shape"
        );
    }
}

#[test]
fn selected_source_evidence_preserves_the_complete_multiline_body() {
    assert!(MULTILINE_EVIDENCE.len() > 120);
    assert!(MULTILINE_EVIDENCE.contains('\n'));
    let seed = seed_with_source(Some(MULTILINE_EVIDENCE));
    let args = arguments(&seed, Some(MULTILINE_EVIDENCE), Some("Engineering"));
    let id = seed.ids["multiline-evidence"].clone();
    let dispatcher = Dispatcher::new(seed.registry, "p01-evidence", "test", "test", None);
    let response = call(&dispatcher, args);
    assert_eq!(response["result"]["isError"], false, "{response}");
    let data = &response["result"]["structuredContent"]["data"];
    assert_receipt(data, &seed.fixture.model);
    let row = data["items"].as_array().expect("selected source items").iter()
        .find(|row| row["id"].as_str() == Some(id.as_str()))
        .expect("the native index must return the extra source queried by its complete body");
    assert_eq!(row["bestSpan"].as_str(), Some(MULTILINE_EVIDENCE),
        "selected source evidence must retain all sentences and original newlines verbatim");
}

#[test]
fn selected_compact_text_reports_zero_when_the_authorized_scope_has_no_sources() {
    let seed = seed();
    let args = arguments(&seed, None, Some("no-such-authorized-wing"));
    let dispatcher = Dispatcher::new(seed.registry, "p01-empty", "test", "test", None);
    let response = call(&dispatcher, args);
    assert_eq!(response["result"]["isError"], false, "{response}");
    assert_eq!(response["result"]["structuredContent"]["data"]["items"], json!([]));
    assert_selected_compact_text(&response, 0);
}

#[test]
fn unavailable_selected_lower_uses_the_recall_refusal_code() {
    let seed = seed();
    let args = arguments(&seed, None, None);
    // Close only this test's disposable in-memory estate. Its retained registry
    // handle now forces a finite real lower failure, with no process or I/O fault.
    seed.registry.default.coord.lock().expect("coordinator")
        .close(&seed.registry.default.handle).expect("close disposable estate");
    let dispatcher = Dispatcher::new(seed.registry, "p01-unavailable", "test", "test", None);
    let response = call(&dispatcher, args);
    assert_eq!(response["result"]["isError"], true, "{response}");
    assert_eq!(response["result"]["structuredContent"]["error"]["code"], "recall_unavailable",
        "a selected recall lower failure must use the recall operation's refusal vocabulary");
    assert_eq!(response["result"]["structuredContent"]["error"]["retryable"], false);
}
