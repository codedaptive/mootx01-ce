// codechi:test rit
//! Refusals: a v2 search naming a mounted estate is refused as an unknown estate (T5),
//! and `validate_mounts` checks the serve posture against the mount count (T10).

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_host::{EstateHost, EstateHostOwnership};
use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JSONRPCRequest;
use aria_mcp::runtime::validate_mounts;
use uuid::Uuid;

use crate::hermetic_config::hermetic_config;
use crate::open_transient_mount::open_transient_mount;

use super::support::coordinator_holds;

/// Sends `moot_memory_search` for `estate_id` through the public dispatcher and
/// reduces the refusal to the fields the contract compares: the refusal flag,
/// the error code, the error message and the rendered text. A protocol-level
/// error or a successful result fails the test, because the probe is only
/// meaningful when both estate ids are refused as tool results.
fn search_refusal(dispatcher: &Dispatcher, estate_id: Uuid) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": "moot_memory_search",
            "arguments": { "query": "estate host probe", "estate_id": estate_id.to_string() },
        },
    })).unwrap())
    .expect("tools/call request must decode");
    let response = serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded())
        .expect("JSON-RPC response must serialize");
    assert!(
        response.get("error").is_none(),
        "expected a tool result for estate {estate_id}, not a protocol error: {response}"
    );
    let result = &response["result"];
    assert_eq!(
        result["isError"],
        serde_json::json!(true),
        "a search naming estate {estate_id} must be refused, not answered: {result}"
    );
    serde_json::json!({
        "isError": result["isError"],
        "code": result["structuredContent"]["error"]["code"],
        "message": result["structuredContent"]["error"]["message"],
        "text": result["content"][0]["text"],
    })
}

// ---------------------------------------------------------------------------
// T5: refused. A v2 search that names a mounted `.host` estate in the same
// coordinator is refused with the same code, message and text as a search
// that names an estate nobody opened.
// ---------------------------------------------------------------------------

#[test]
fn t05_v2_search_refuses_a_mounted_estate_exactly_as_an_unknown_estate() {
    let registry = EstateRegistry::new_inmemory();
    let mount = open_transient_mount(&registry);
    let mount_id = mount.estate_id;
    let mount_handle = mount.handle;
    let (_pool, config) = hermetic_config(EstateHostOwnership::Host);
    let mut host = EstateHost::new(mount, config);
    host.start().expect("the mounted host must start");
    assert!(
        coordinator_holds(&registry, &mount_handle),
        "the mount must be open in the same coordinator the dispatcher serves"
    );

    let unknown_id = Uuid::new_v4();
    let dispatcher = Dispatcher::new(registry, "aria-mcp-test", "test", "test-serial", None)
        .with_posture(EstatePosture::Live);

    let mounted = search_refusal(&dispatcher, mount_id);
    let unknown = search_refusal(&dispatcher, unknown_id);

    assert_eq!(
        mounted, unknown,
        "a mounted estate must be refused exactly as an unknown estate is refused"
    );
    assert_eq!(
        unknown["code"],
        serde_json::json!("invalid_argument"),
        "a non-default estate on moot_memory_search is refused with the invalid_argument code, as the Swift selected gate refuses it (R-166 item 1)"
    );
    host.stop();
}

// ---------------------------------------------------------------------------
// T10: refusals in composition. `validate_mounts` is a pure check of the serve's
// posture against its mount count: it opens nothing and reads no estate. In
// `run_mounted` it runs before any estate opens, and its Err ends the serve with
// status 1, because mounts on the stdio arm and mounts under the frozen posture
// describe the whole serve. A repeated estate is not its concern: the serve skips
// a mount whose directory or estate file is already served before that mount
// opens (R-301), and the coordinator refuses a repeated estate UUID inside the
// open. No mounts are accepted under any posture, and mounts are accepted on the
// HTTP arm under the live posture.
// ---------------------------------------------------------------------------

#[test]
fn t10_validate_mounts_accepts_no_mounts_under_any_posture_and_distinct_http_mounts() {
    assert_eq!(validate_mounts(0, true, false), Ok(()), "no mounts over http, live");
    assert_eq!(validate_mounts(0, false, true), Ok(()), "no mounts, frozen, stdio");
    assert_eq!(validate_mounts(2, true, false), Ok(()), "two mounts over http, live");
}

#[test]
fn t10_validate_mounts_refuses_mounts_under_the_frozen_posture() {
    let message = validate_mounts(1, true, true).expect_err("mounts under the frozen posture must be refused");
    assert!(!message.is_empty(), "the refusal must say why");
}

#[test]
fn t10_validate_mounts_refuses_mounts_on_the_stdio_arm() {
    let message = validate_mounts(1, false, false).expect_err("mounts on the stdio arm must be refused");
    assert!(!message.is_empty(), "the refusal must say why");
}
