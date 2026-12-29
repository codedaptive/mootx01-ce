// codechi:test zit
use serde_json::json;

use super::support::{call, dispatcher, is_success, search};

// ---------------------------------------------------------------------------
// frontier_k — must be an integer; string is a decode error
// ---------------------------------------------------------------------------

#[test]
fn frontier_k_integer_is_accepted() {
    let d = dispatcher();
    let r = search(&d, json!({"frontier_k": 64}));
    assert!(is_success(&r), "frontier_k integer must be accepted; got: {r}");
}

#[test]
fn frontier_k_string_is_a_decode_error() {
    // The catalog declares frontier_k as integer; a string is a -32602 decode error.
    let d = dispatcher();
    let r = call(&d, "moot_memory_search", json!({"query": "test", "frontier_k": "64"}));
    // A decode error surfaces as a JSONRPC error, not as isError:true in the result.
    assert_eq!(
        r["error"]["code"],
        json!(-32602),
        "frontier_k string must produce a -32602 decode error; got: {r}"
    );
}

// ---------------------------------------------------------------------------
// frontier_k value reaches the decoded request (discriminates "dropped before engine")
//
// The integer-accepted test above only asserts no error; it passes even if
// frontier_k is decoded then silently dropped before the request struct.
// This test calls V2MemorySearchRequest::decode directly and asserts
// frontier_k carries the supplied value — fails if it is dropped anywhere
// between the JSON argument and the stored request.
// ---------------------------------------------------------------------------

#[test]
fn frontier_k_value_is_preserved_in_decoded_request() {
    use serving_lib::JsonValue;
    use aria_mcp::v2::core_memory::V2MemorySearchRequest;

    // Convert serde_json::Value to the internal JsonValue via the From impl.
    let value: JsonValue = serde_json::json!({
        "query": "sentinel",
        "frontier_k": 128,
    })
    .try_into().unwrap();
    let request = V2MemorySearchRequest::decode(&value)
        .expect("valid memory search with frontier_k:128 must decode");
    assert_eq!(
        request.frontier_k,
        Some(128),
        "frontier_k must carry the supplied value; dropping it before the request would cause this to fail"
    );
}
