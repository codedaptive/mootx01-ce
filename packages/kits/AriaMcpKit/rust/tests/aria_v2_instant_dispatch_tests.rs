// codechi:test rit
//! A lens instant goes through the caller-instant accept set at the
//! dispatcher: `moot_lens_drift` with `splitAt` on a day the month does not
//! have is the lens refusal, while a real day runs.

use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use serving_lib::JSONRPCRequest;
use serde_json::{json, Value};

fn call(dispatcher: &Dispatcher, name: &str, arguments: Value) -> Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })).unwrap())
    .expect("test request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

#[test]
fn a_lens_instant_outside_the_accept_set_is_refused_at_the_dispatcher() {
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "ARIA_MCP_Rust", "test", "test-serial", None);
    let valid = call(&dispatcher, "moot_lens_drift", json!({"splitAt": "2020-03-01T00:00:00Z"}));
    assert_eq!(valid["result"]["isError"], false, "a real day runs the lens: {valid}");
    let rolled = call(&dispatcher, "moot_lens_drift", json!({"splitAt": "2020-02-30T00:00:00Z"}));
    assert_eq!(rolled["result"]["isError"], true, "{rolled}");
    assert_eq!(rolled["result"]["structuredContent"]["error"]["code"], "lens_unavailable", "{rolled}");
}
