// codechi:test rit
//! The serialized structured payload rides as the LAST text block of a v2
//! result, so a text-only client (Claude Desktop) receives the answer.
use serde_json::{json, Value};

use super::{append_structured_text, apply_hint};

fn texts(result: &Value) -> Vec<String> {
    result["content"]
        .as_array()
        .map(|a| a.iter().filter_map(|b| b["text"].as_str().map(str::to_owned)).collect())
        .unwrap_or_default()
}

#[test]
fn trailing_block_is_the_structured_payload_with_sorted_keys() {
    let result = json!({
        "content": [{ "type": "text", "text": "moot_estate_ping completed for estate abc." }],
        "structuredContent": { "tool": "moot_estate_ping", "data": { "wings": ["Personal"], "estate_id": "abc" } },
        "isError": false,
    });
    let out = append_structured_text(result.clone());
    let t = texts(&out);
    assert_eq!(t.len(), 2);
    assert_eq!(t[0], "moot_estate_ping completed for estate abc.");
    let parsed: Value = serde_json::from_str(&t[1]).unwrap();
    assert_eq!(parsed, result["structuredContent"]);
    assert!(t[1].starts_with("{\"data\":{\"estate_id\":\"abc\""), "sorted keys: {}", t[1]);
}

#[test]
fn idempotent_and_carries_an_earlier_hint() {
    let base = json!({
        "content": [{ "type": "text", "text": "found 0 candidate memories" }],
        "structuredContent": { "tool": "moot_memory_search", "data": { "results": [] } },
        "isError": false,
    });
    let hinted = apply_hint(base, "narrow the query");
    let once = append_structured_text(hinted);
    let twice = append_structured_text(once.clone());
    assert_eq!(once, twice);
    let t = texts(&once);
    assert_eq!(t.len(), 2);
    assert!(t[1].contains("\"hint\":\"narrow the query\""));
}

#[test]
fn refusals_get_the_block_and_bare_results_are_untouched() {
    let refusal = json!({
        "content": [{ "type": "text", "text": "no such memory" }],
        "structuredContent": { "tool": "moot_memory_get", "error": { "code": "not_found" } },
        "isError": true,
    });
    let t = texts(&append_structured_text(refusal));
    assert_eq!(t.len(), 2);
    assert!(t[1].contains("\"code\":\"not_found\""));
    let bare = json!({ "content": [{ "type": "text", "text": "plain" }], "isError": false });
    assert_eq!(append_structured_text(bare.clone()), bare);
}
