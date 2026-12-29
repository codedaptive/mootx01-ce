//! Setup shared by the `moot_memory_search` argument tests: a dispatcher over an
//! empty in-memory estate and the v2 `tools/call` helpers.

use aria_mcp::{
    dispatcher::Dispatcher,
    estate_registry::EstateRegistry,
};
use serving_lib::JSONRPCRequest;
use serde_json::json;

pub(super) fn dispatcher() -> Dispatcher {
    let registry = EstateRegistry::new_inmemory();
    Dispatcher::new(registry, "test", "test", "test", None)
}

/// Drive a tools/call through the v2 dispatch path.
pub(super) fn call(dispatcher: &Dispatcher, tool: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": tool, "arguments": arguments}
    })).unwrap())
    .unwrap();
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).unwrap()
}

/// Drive a search on an empty estate. With no content seeded the result is an
/// empty list — but isError must be false for the argument to be accepted.
pub(super) fn search(dispatcher: &Dispatcher, extra: serde_json::Value) -> serde_json::Value {
    let mut args = json!({"query": "test"});
    if let (Some(obj), Some(ext)) = (args.as_object_mut(), extra.as_object()) {
        for (k, v) in ext {
            obj.insert(k.clone(), v.clone());
        }
    }
    call(dispatcher, "moot_memory_search", args)
}

pub(super) fn is_success(r: &serde_json::Value) -> bool {
    r["result"]["isError"] == json!(false)
}
