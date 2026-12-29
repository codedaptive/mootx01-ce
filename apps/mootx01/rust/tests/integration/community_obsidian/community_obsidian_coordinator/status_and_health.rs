//! status projections and the health check.

use mootx01_cli::test_support::community::obsidian::{Scratch, ESTATE};
use serde_json::json;
use std::fs;

use super::support::{CoordinatorSteps, STAMP};

#[test]
fn vault_removed_mid_run_interrupted() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.select(&c);
    assert_eq!(c.enable()["structuredContent"], json!({"outcome":"enabled"}));
    fs::remove_dir(&f.vault).unwrap();
    c.check_health();
    assert_eq!(c.status()["structuredContent"], json!({"state":"interrupted", "reason":"vault-access-revoked", "retryable":true, "checkpointAt":STAMP, "recordCount":0}));
    assert_eq!(c.authorization()["structuredContent"], json!({"state":"needsRenewal", "vaultURL":f.url(), "displayName":"Notes", "reason":"vault-access-revoked"}));
    let state = f.read("obsidian-state.json");
    assert_eq!(state["interruptedReason"], "vault-access-revoked");
    assert_eq!(state["interruptedRetryable"], true);
    assert!(*f.sync.stops.lock().unwrap() >= 1);
}

#[test]
fn status_checkpoint_invariants() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.select(&c);
    for state in [json!({"enabled":false,"checkpointAt":STAMP}),
                  json!({"enabled":false,"recordCount":3}),
                  json!({"enabled":false,"checkpointAt":"not-a-date","recordCount":3})] {
        f.state(state);
        assert_eq!(c.status()["structuredContent"], json!({"state":"paused"}));
    }
    f.state(json!({"enabled":false,"checkpointAt":"2025-11-16T13:33:20Z","recordCount":3}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"paused","checkpointAt":STAMP,"recordCount":3}));
}

#[test]
fn status_prioritizes_missing_renewal_paused_and_persisted_interruption() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.state(json!({"enabled":true,"checkpointAt":STAMP,"recordCount":4,"interruptedReason":"terminal","interruptedRetryable":false}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"blocked","reason":"vault-authorization-missing"}));
    f.auth(ESTATE, &f.url(), true, Some("another-reason"));
    assert_eq!(c.status()["structuredContent"], json!({"state":"interrupted","reason":"vault-access-revoked","retryable":true,"checkpointAt":STAMP,"recordCount":4}));
    f.auth(ESTATE, &f.url(), false, None);
    assert_eq!(c.status()["structuredContent"], json!({"state":"interrupted","reason":"terminal","retryable":false,"checkpointAt":STAMP,"recordCount":4}));
    f.state(json!({"enabled":false,"checkpointAt":STAMP,"recordCount":4,"interruptedReason":"terminal","interruptedRetryable":false}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"paused","checkpointAt":STAMP,"recordCount":4}));
    f.state(json!({"enabled":true}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"idle"}));
}

#[test]
fn health_check_is_noop_when_not_running() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.select(&c);
    fs::remove_dir(&f.vault).unwrap();
    c.check_health();
    assert_eq!(c.authorization()["structuredContent"], json!({"state":"valid","vaultURL":f.url(),"displayName":"Notes"}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"paused"}));
    assert!(!f.root.path().join("obsidian-state.json").exists());
}
