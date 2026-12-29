//! Setup shared by the server-loop advisory tests: the advisory literals, a
//! fixed advisory provider, and the stdio loop driver.

use std::io::Cursor;
use std::sync::Arc;

use aria_mcp::{
    dispatcher::UpdateAdvisoryProvider,
    server::{run_stdio_loop, ServerConfig},
};

// ---------------------------------------------------------------------------
// Shared constants — same literals used by `aria_v2_advisory_dispatch_tests`
// ---------------------------------------------------------------------------

/// Advisory injected as `version_skew` for positive cases.
pub(super) const SKEW_ADVISORY: &str =
    "plugin 1.0.15 expects binary \u{2265} 1.0.15; binary is 1.0.11 \u{2014} run `mootx01 upgrade`";

/// Advisory injected as `update_available` for positive cases.
pub(super) const UPDATE_ADVISORY: &str =
    "v9.9.9 is available (installed 1.0.33) \u{2014} upgrade with `mootx01 upgrade`";

/// Build a provider that always returns the given advisory string.
pub(super) fn fixed_provider(advisory: &'static str) -> UpdateAdvisoryProvider {
    Arc::new(move || Some(advisory.to_owned()))
}

/// Run one `tools/call` request through the stdio server loop and return the
/// first JSON-RPC response parsed as a Value. The config is consumed by
/// `run_stdio_loop` so each test constructs its own.
pub(super) fn call_via_loop(cfg: ServerConfig, tool: &str) -> serde_json::Value {
    let frame = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": tool, "arguments": {} }
    });
    let mut input = serde_json::to_vec(&frame).unwrap();
    input.push(b'\n');

    let reader = Cursor::new(input);
    let mut writer = Vec::<u8>::new();
    run_stdio_loop(reader, &mut writer, cfg);

    let line = writer
        .split(|&b| b == b'\n')
        .find(|l| !l.is_empty())
        .expect("expected at least one response line");
    serde_json::from_slice(line).expect("response must be valid JSON")
}

/// Extract `result.structuredContent.data` from a response Value.
pub(super) fn data(response: &serde_json::Value) -> &serde_json::Value {
    &response["result"]["structuredContent"]["data"]
}
