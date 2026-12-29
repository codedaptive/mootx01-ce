// codechi:test zit
use super::*;
use serde_json::json;

#[test]
fn http_entry_with_no_env_is_ours_default() {
    let entry = json!({"type": "http", "url": "http://127.0.0.1:4242"});
    assert_eq!(classify(&entry), McpEntryOwnership::OursDefault);
}

#[test]
fn command_entry_with_empty_env_is_ours_default() {
    let entry = json!({"command": "/usr/local/bin/mootx01", "args": ["proxy"], "env": {}});
    assert_eq!(classify(&entry), McpEntryOwnership::OursDefault);
}

/// An env block never selects an estate, so it never makes our entry
/// foreign.
#[test]
fn env_block_does_not_mark_foreign() {
    let entry = json!({
        "command": "/usr/local/bin/mootx01",
        "args": ["proxy"],
        "env": {"MOOTX01_HTTP_PORT": "4242", "SOME_UNRELATED_KEY": "/Users/dev/rig-a"},
    });
    assert_eq!(classify(&entry), McpEntryOwnership::OursDefault);
}

/// `--db` selects another estate: both spellings mark the entry foreign.
#[test]
fn db_argument_is_foreign() {
    for args in [json!(["serve", "--db", "rig-a"]), json!(["serve", "--db=rig-a"])] {
        let entry = json!({"command": "/usr/local/bin/mootx01", "args": args});
        match classify(&entry) {
            McpEntryOwnership::Foreign(reason) => assert!(reason.contains("--db"), "{reason}"),
            other => panic!("expected Foreign, got {other:?}"),
        }
    }
}

// --- Positive shape check ---

#[test]
fn malformed_empty_entry_never_ours_default() {
    let entry = json!({});
    match classify(&entry) {
        McpEntryOwnership::Foreign(_) => {}
        other => panic!("expected Foreign for a malformed {{}} entry, got {other:?}"),
    }
}

#[test]
fn foreign_command_under_our_key_never_ours_default() {
    // Structurally valid, no env override at all — but the command does
    // not resolve to mootx01, so it must not classify as ours.
    let entry = json!({"command": "/usr/bin/some-other-server", "args": ["--stdio"]});
    match classify(&entry) {
        McpEntryOwnership::Foreign(_) => {}
        other => panic!("expected Foreign for a foreign command entry, got {other:?}"),
    }
}

#[test]
fn mootx01_command_without_recognized_args_never_ours_default() {
    let entry = json!({"command": "/usr/local/bin/mootx01", "args": ["--version"]});
    match classify(&entry) {
        McpEntryOwnership::Foreign(_) => {}
        other => panic!("expected Foreign for an unrecognized args shape, got {other:?}"),
    }
}

#[test]
fn loopback_url_nonstandard_port_never_ours_default() {
    // Structurally a loopback HTTP entry, but not on the exact port this
    // installer writes — may be a different, deliberately-scoped daemon
    // instance, so it is reported rather than assumed identical.
    let entry = json!({"type": "http", "url": "http://127.0.0.1:9999"});
    match classify(&entry) {
        McpEntryOwnership::Foreign(reason) => assert!(!reason.is_empty()),
        other => panic!("expected Foreign for a nonstandard-port loopback URL, got {other:?}"),
    }
}

#[test]
fn non_loopback_url_never_ours_default() {
    let entry = json!({"type": "http", "url": "http://example.com:4242"});
    match classify(&entry) {
        McpEntryOwnership::Foreign(_) => {}
        other => panic!("expected Foreign for a non-loopback host, got {other:?}"),
    }
}

#[test]
fn localhost_loopback_shape_is_ours_default() {
    let entry = json!({"url": "http://localhost:4242"});
    assert_eq!(classify(&entry), McpEntryOwnership::OursDefault);
}

#[test]
fn legacy_bare_serve_command_is_ours_default() {
    let entry = json!({"command": "/usr/local/bin/mootx01", "args": ["serve"], "env": {}});
    assert_eq!(classify(&entry), McpEntryOwnership::OursDefault);
}
