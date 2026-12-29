// codechi:test zit

use crate::free_loopback_port::free_loopback_port;
use crate::held_server::HeldServer;
use crate::support::Scratch;
use serde_json::{json, Value};

#[test]
fn http_port_serves_json_rpc_over_http() {
    let scratch = Scratch::new();
    let port = free_loopback_port();
    let port_value = port.to_string();
    let mut server = HeldServer::spawn(
        &scratch,
        &["--in-memory"],
        &[("MOOTX01_HTTP_PORT", Some(&port_value))],
    );
    let initialize = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                   "clientInfo": {"name": "http-test", "version": "1.0"}}
    });
    let (status, body) = server.post(port, &initialize.to_string());
    assert_eq!(status, 200, "initialize: {body}; stderr: {}", server.stderr());
    let response: Value = serde_json::from_str(&body).expect("initialize JSON response");
    assert_eq!(response["id"], 1, "initialize: {response}");
    assert!(response.get("result").is_some(), "initialize: {response}");
    assert!(response.get("error").is_none(), "initialize: {response}");

    let (status, body) = server.post(port, &json!({
        "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}
    }).to_string());
    assert_eq!(status, 200, "tools/list: {body}; stderr: {}", server.stderr());
    let response: Value = serde_json::from_str(&body).expect("tools/list JSON response");
    assert_eq!(response["id"], 2, "tools/list: {response}");
    let tools = response["result"]["tools"].as_array().expect("tools/list result.tools");
    for name in ["moot_file_memory", "moot_memory_search"] {
        assert!(tools.iter().any(|tool| tool["name"] == name), "missing {name}: {response}");
    }
    assert!(server.is_running(), "aria-mcp exited after HTTP response; stderr: {}", server.stderr());
}
