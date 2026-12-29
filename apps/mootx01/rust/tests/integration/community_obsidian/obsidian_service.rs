//! `CommunityObsidianCoordinator`'s service lifecycle: start, stop, the
//! interruption mark and the vault health check.
//!
//! Integration group: it creates and removes a vault folder and reads and
//! writes the Obsidian sidecars in a temporary layout directory.

use mootx01_cli::test_support::community::obsidian::{CommunityObsidianCoordinatorTestAccess, Scratch, OTHER};
use mootx01_cli::test_support::community::obsidian::RuntimePhase;
use serde_json::json;

#[test]
fn health_check_with_the_vault_present_changes_nothing() {
    let s = Scratch::new();
    let c = s.coordinator();
    c.select_vault(s.url().as_bytes(), "Notes");
    c.enable();
    let state = s.read("obsidian-state.json");
    c.check_health();
    assert_eq!(s.read("obsidian-state.json"), state);
    assert_eq!(*s.sync.stops.lock().unwrap(), 0);
    assert_eq!(c.authorization()["structuredContent"], json!({"state":"valid", "vaultURL":s.url(), "displayName":"Notes"}));
}

#[test]
fn vault_loss_marks_whatever_authorization_is_stored() {
    let s = Scratch::new();
    let c = s.coordinator();
    c.select_vault(s.url().as_bytes(), "Notes");
    c.enable();
    s.write("obsidian-authorization.json", json!({"estateID":OTHER, "vaultURL":"file:///other", "displayName":"Other",
                                                  "bookmarkData":"", "needsRenewal":false}));
    std::fs::remove_dir(&s.vault).unwrap();
    c.check_health();
    let auth = s.read("obsidian-authorization.json");
    assert_eq!(auth["estateID"], "AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA");
    assert_eq!(auth["needsRenewal"], true);
    assert_eq!(auth["renewalReason"], "vault-access-revoked");
}

#[test]
fn a_failed_start_leaves_the_phase_starting_and_writes_nothing() {
    let s = Scratch::new();
    let c = s.coordinator();
    *s.sync.fail.lock().unwrap() = true;
    let mut runtime = c.runtime();
    assert_eq!(c.start_service(&mut runtime, &s.vault), Err("start failed".to_owned()));
    assert_eq!(runtime.phase, RuntimePhase::Starting);
    assert!(!s.root.path().join("obsidian-state.json").exists());
}

#[test]
fn a_start_runs_on_the_vault_and_counts_the_start() {
    let s = Scratch::new();
    std::fs::write(s.vault.join("a.md"), "a").unwrap();
    let c = s.coordinator();
    let mut runtime = c.runtime();
    c.start_service(&mut runtime, &s.vault).unwrap();
    assert_eq!(runtime.phase, RuntimePhase::Running { vault: s.vault.clone() });
    assert_eq!(runtime.starts, 1);
    drop(runtime);
    assert_eq!(s.read("obsidian-state.json"), json!({"enabled":false, "checkpointAt":"2025-11-16T13:33:20.000Z", "recordCount":1}));
}

#[test]
fn stop_leaves_an_interruption_and_stops_no_sync() {
    let s = Scratch::new();
    let c = s.coordinator();
    let mut runtime = c.runtime();
    c.mark_interrupted(&mut runtime, "vault-access-revoked", true);
    c.stop_service(&mut runtime);
    assert_eq!(runtime.phase, RuntimePhase::Interrupted { reason: "vault-access-revoked".into(), retryable: true });
    assert_eq!(*s.sync.stops.lock().unwrap(), 0);
}
