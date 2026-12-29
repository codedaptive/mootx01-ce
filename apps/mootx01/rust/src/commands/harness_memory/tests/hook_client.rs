// codechi:test zut
//! Tests: The hook-path HTTP client timeouts.

use super::super::*;

// ── Hook-path timeout constants ───────────────────────────────────────────

#[test]
fn hook_timeout_constants_are_2_seconds() {
    // These constants gate the hook-path HTTP client. Raising them above 2s
    // risks freezing Claude Code's PreToolUse dispatch; lowering them below
    // ~0.5s risks spurious timeouts on a loaded machine. Do not change without
    // understanding the latency contract with Claude Code's hook dispatcher.
    assert_eq!(HOOK_CONNECT_TIMEOUT_SECS, 2, "hook connect timeout must be 2s");
    assert_eq!(HOOK_READ_TIMEOUT_SECS, 2, "hook read timeout must be 2s");
}

#[test]
fn hook_post_frame_fails_fast_on_non_listening_port() {
    // A port that is not listening returns ECONNREFUSED immediately.
    // This verifies hook_post_frame returns Err (triggering allow-through)
    // rather than hanging for HOOK_READ_TIMEOUT_SECS seconds.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener); // close — port is now not listening
    let result = hook_post_frame(port, br#"{"jsonrpc":"2.0"}"#);
    assert!(result.is_err(), "hook_post_frame must fail on non-listening port");
}
