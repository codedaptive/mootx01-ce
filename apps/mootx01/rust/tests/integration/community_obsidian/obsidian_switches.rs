//! `CommunityObsidianCoordinator`'s select_vault, enable and disable.
//!
//! Integration group: it reads and writes obsidian-authorization.json and
//! obsidian-state.json in a temporary layout directory with a vault folder.

use mootx01_cli::test_support::community::obsidian::{Scratch, SyncEvent, OTHER};
use mootx01_cli::test_support::community::transfer::encode_base64;
use serde_json::json;

const STAMP: &str = "2025-11-16T13:33:20.000Z";

#[test]
fn select_replaces_a_foreign_or_revoked_authorization_with_a_valid_one() {
    let s = Scratch::new();
    s.write("obsidian-authorization.json", json!({"estateID":OTHER, "vaultURL":"file:///old", "displayName":"Old",
                                                  "bookmarkData":"", "needsRenewal":true, "renewalReason":"vault-access-revoked"}));
    let c = s.coordinator();
    c.select_vault(s.url().as_bytes(), "Notes");
    assert_eq!(s.read("obsidian-authorization.json"), json!({
        "estateID":"12345678-1234-5678-90AB-1234567890AB", "vaultURL":s.url(), "displayName":"Notes",
        "bookmarkData":encode_base64(s.url().as_bytes()), "needsRenewal":false
    }));
    assert_eq!(c.authorization()["structuredContent"], json!({"state":"valid", "vaultURL":s.url(), "displayName":"Notes"}));
}

#[test]
fn select_keeps_the_bookmark_text_unchanged() {
    let s = Scratch::new();
    let url = format!("FILE://localhost{}/", s.vault.display());
    assert_eq!(s.coordinator().select_vault(url.as_bytes(), "Notes")["structuredContent"],
               json!({"outcome":"selected", "vaultURL":url, "displayName":"Notes"}));
}

#[test]
fn enable_clears_a_persisted_interruption_and_rewrites_the_checkpoint() {
    let s = Scratch::new();
    let c = s.coordinator();
    c.select_vault(s.url().as_bytes(), "Notes");
    s.write("obsidian-state.json", json!({"enabled":false, "checkpointAt":"2020-01-01T00:00:00.000Z", "recordCount":9,
                                          "interruptedReason":"terminal", "interruptedRetryable":false}));
    assert_eq!(c.enable()["structuredContent"], json!({"outcome":"enabled"}));
    assert_eq!(s.read("obsidian-state.json"), json!({"enabled":true, "checkpointAt":STAMP, "recordCount":0}));
}

#[test]
fn enable_while_running_stops_the_running_sync_first() {
    let s = Scratch::new();
    let c = s.coordinator();
    c.select_vault(s.url().as_bytes(), "Notes");
    c.enable();
    c.enable();
    assert_eq!(*s.sync.events.lock().unwrap(), vec![
        SyncEvent::Start(s.vault.clone()),
        SyncEvent::Stop,
        SyncEvent::Start(s.vault.clone()),
    ]);
}

#[test]
fn disable_when_never_enabled_writes_disabled_and_stops_nothing() {
    let s = Scratch::new();
    assert_eq!(s.coordinator().disable()["structuredContent"], json!({"outcome":"disabledOnly"}));
    assert_eq!(s.read("obsidian-state.json"), json!({"enabled":false}));
    assert_eq!(*s.sync.stops.lock().unwrap(), 0);
}
