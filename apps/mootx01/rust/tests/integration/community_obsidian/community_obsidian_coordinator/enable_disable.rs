//! select_vault then enable, disable, and the enable refusals and start failure.

use mootx01_cli::test_support::community::obsidian::{decode_base64, Scratch, ESTATE};
use serde_json::json;
use std::fs;

use super::support::{CoordinatorSteps, STAMP};

#[test]
fn select_then_enable_converges() {
    let f = Scratch::new();
    fs::write(f.vault.join("one.md"), "note").unwrap();
    let c = f.coordinator();
    f.select(&c);
    let auth = f.read("obsidian-authorization.json");
    assert_eq!(auth["estateID"], "12345678-1234-5678-90AB-1234567890AB");
    assert_eq!(auth["vaultURL"], f.url());
    assert_eq!(auth["displayName"], "Notes");
    assert_eq!(auth["needsRenewal"], false);
    assert!(auth.get("renewalReason").is_none());
    assert_eq!(decode_base64(auth["bookmarkData"].as_str().unwrap()).unwrap(), f.url().as_bytes());
    assert!(!f.root.path().join("obsidian-state.json").exists());
    assert_eq!(c.enable()["structuredContent"], json!({"outcome":"enabled"}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"idle", "checkpointAt":STAMP, "recordCount":1}));
    assert_eq!(*f.sync.starts.lock().unwrap(), vec![f.vault.clone()]);
    assert_eq!(f.read("obsidian-state.json"), json!({"enabled":true,"checkpointAt":STAMP,"recordCount":1}));
}

#[test]
fn checkpoint_survives_restart() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.select(&c);
    assert_eq!(c.enable()["structuredContent"], json!({"outcome":"enabled"}));
    assert_eq!(c.disable()["structuredContent"], json!({"outcome":"disabledOnly"}));
    let next = f.coordinator();
    assert_eq!(next.status()["structuredContent"], json!({"state":"paused", "checkpointAt":STAMP, "recordCount":0}));
}

#[test]
fn disable_preserves_vault_content() {
    let f = Scratch::new();
    fs::write(f.vault.join("note.md"), "Preserve me").unwrap();
    let c = f.coordinator();
    f.select(&c);
    assert_eq!(c.enable()["structuredContent"], json!({"outcome":"enabled"}));
    assert_eq!(c.disable()["structuredContent"], json!({"outcome":"disabledOnly"}));
    assert_eq!(fs::read_to_string(f.vault.join("note.md")).unwrap(), "Preserve me");
    assert_eq!(c.status()["structuredContent"], json!({"state":"paused", "checkpointAt":STAMP, "recordCount":1}));
    assert_eq!(f.read("obsidian-state.json"), json!({"enabled":false,"checkpointAt":STAMP,"recordCount":1}));
}

#[test]
fn enable_after_disable_reenables() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.select(&c);
    assert_eq!(c.enable()["structuredContent"], json!({"outcome":"enabled"}));
    assert_eq!(c.disable()["structuredContent"], json!({"outcome":"disabledOnly"}));
    assert_eq!(c.enable()["structuredContent"], json!({"outcome":"enabled"}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"idle", "checkpointAt":STAMP, "recordCount":0}));
    assert_eq!(*f.sync.starts.lock().unwrap(), vec![f.vault.clone(), f.vault.clone()]);
}

#[test]
fn enable_refuses_renewal_unreadable_and_missing_vault() {
    let f = Scratch::new();
    let c = f.coordinator();
    for (url, renewal) in [(f.url(), true), ("https://example.com".into(), false),
                           (format!("file://{}", f.root.path().join("missing").display()), false)] {
        f.auth(ESTATE, &url, renewal, None);
        assert_eq!(c.enable()["structuredContent"], json!({"outcome":"refused","reason":"vault-authorization-missing"}));
    }
    assert_eq!(f.read("obsidian-authorization.json")["needsRenewal"], true);
    assert_eq!(f.read("obsidian-authorization.json")["renewalReason"], "vault-access-revoked");
    assert!(f.sync.starts.lock().unwrap().is_empty());
}

#[test]
fn enable_start_failure_persists_retryable_interruption() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.select(&c);
    *f.sync.fail.lock().unwrap() = true;
    assert_eq!(c.enable()["structuredContent"], json!({"outcome":"failed","reason":"unexpected-failure"}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"interrupted","reason":"vault-access-revoked","retryable":true}));
    assert_eq!(f.read("obsidian-state.json"), json!({"enabled":true,"interruptedReason":"vault-access-revoked","interruptedRetryable":true}));
}

#[test]
fn disable_always_reports_disabled_only_and_keeps_interruption() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.state(json!({"enabled":true,"checkpointAt":STAMP,"recordCount":2,"interruptedReason":"terminal","interruptedRetryable":false}));
    assert_eq!(c.disable()["structuredContent"], json!({"outcome":"disabledOnly"}));
    assert_eq!(c.disable()["structuredContent"], json!({"outcome":"disabledOnly"}));
    assert_eq!(f.read("obsidian-state.json"), json!({"enabled":false,"checkpointAt":STAMP,"recordCount":2,"interruptedReason":"terminal","interruptedRetryable":false}));
}
