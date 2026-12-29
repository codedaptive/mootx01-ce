//! `CommunityObsidianCoordinator::status` and `::authorization` over the
//! sidecars they read.
//!
//! Integration group: it writes obsidian-authorization.json and
//! obsidian-state.json in a temporary layout directory and reads them back
//! through the coordinator.

use mootx01_cli::test_support::community::obsidian::{Scratch, ESTATE, OTHER};
use serde_json::json;

fn auth(s: &Scratch, estate: &str, renewal: bool) {
    s.write("obsidian-authorization.json", json!({"estateID":estate, "vaultURL":s.url(), "displayName":"Notes",
                                                  "bookmarkData":"", "needsRenewal":renewal, "renewalReason":"vault-access-revoked"}));
}

#[test]
fn a_foreign_authorization_needing_renewal_is_still_blocked() {
    let s = Scratch::new();
    auth(&s, OTHER, true);
    s.write("obsidian-state.json", json!({"enabled":true, "checkpointAt":"2025-11-16T13:33:20Z", "recordCount":2}));
    assert_eq!(s.coordinator().status()["structuredContent"], json!({"state":"blocked", "reason":"vault-authorization-missing"}));
}

#[test]
fn a_persisted_interruption_needs_both_fields() {
    let s = Scratch::new();
    auth(&s, ESTATE, false);
    s.write("obsidian-state.json", json!({"enabled":true, "interruptedReason":"terminal"}));
    assert_eq!(s.coordinator().status()["structuredContent"], json!({"state":"idle"}));
    s.write("obsidian-state.json", json!({"enabled":true, "interruptedRetryable":false}));
    assert_eq!(s.coordinator().status()["structuredContent"], json!({"state":"idle"}));
}

#[test]
fn fractional_checkpoint_is_written_back_in_milliseconds() {
    let s = Scratch::new();
    auth(&s, ESTATE, false);
    s.write("obsidian-state.json", json!({"enabled":true, "checkpointAt":"2025-11-16T13:33:20.25Z", "recordCount":5}));
    assert_eq!(s.coordinator().status()["structuredContent"],
               json!({"state":"idle", "checkpointAt":"2025-11-16T13:33:20.250Z", "recordCount":5}));
}

#[test]
fn unreadable_sidecars_read_as_missing_and_disabled() {
    let s = Scratch::new();
    std::fs::write(s.root.path().join("obsidian-authorization.json"), b"{not json").unwrap();
    assert_eq!(s.coordinator().authorization()["structuredContent"], json!({"state":"missing"}));
    auth(&s, ESTATE, false);
    std::fs::write(s.root.path().join("obsidian-state.json"), b"[]").unwrap();
    assert_eq!(s.coordinator().status()["structuredContent"], json!({"state":"paused"}));
}

#[test]
fn status_text_frame_is_the_sorted_object() {
    let s = Scratch::new();
    assert_eq!(s.coordinator().status()["content"],
               json!([{"type":"text", "text":"{\"reason\":\"vault-authorization-missing\",\"state\":\"blocked\"}"}]));
}
