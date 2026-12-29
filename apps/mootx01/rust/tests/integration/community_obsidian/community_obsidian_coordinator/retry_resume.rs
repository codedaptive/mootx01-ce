//! retry and resume_if_enabled: refusals, restarts and start failures.

use mootx01_cli::test_support::community::obsidian::{Scratch, ESTATE, OTHER};
use serde_json::json;

use super::support::{CoordinatorSteps, STAMP};

#[test]
fn retry_from_non_retryable_refused() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.select(&c);
    f.state(json!({"enabled":true, "interruptedReason":"terminal", "interruptedRetryable":false}));
    assert_eq!(c.retry()["structuredContent"], json!({"outcome":"refused", "reason":"sync-not-retryable"}));
    assert!(f.sync.starts.lock().unwrap().is_empty());
}

#[test]
fn retry_refuses_disabled_no_interruption_or_missing_retryable_flag() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.select(&c);
    for state in [json!({"enabled":false,"interruptedReason":"error","interruptedRetryable":true}),
                  json!({"enabled":true}), json!({"enabled":true,"interruptedReason":"error"})] {
        f.state(state);
        assert_eq!(c.retry()["structuredContent"], json!({"outcome":"refused","reason":"sync-not-retryable"}));
    }
    assert!(f.sync.starts.lock().unwrap().is_empty());
}

#[test]
fn retry_refuses_missing_foreign_renewal_and_unreadable_authorization() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.state(json!({"enabled":true,"interruptedReason":"error","interruptedRetryable":true}));
    assert_eq!(c.retry()["structuredContent"], json!({"outcome":"refused","reason":"sync-not-retryable"}));
    for (estate, url, renewal) in [(OTHER, f.url(), false), (ESTATE, f.url(), true), (ESTATE, "https://example.com".into(), false)] {
        f.auth(estate, &url, renewal, None);
        assert_eq!(c.retry()["structuredContent"], json!({"outcome":"refused","reason":"sync-not-retryable"}));
    }
    assert!(f.sync.starts.lock().unwrap().is_empty());
}

#[test]
fn retry_restarts_and_clears_interruption() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.select(&c);
    f.state(json!({"enabled":true,"interruptedReason":"error","interruptedRetryable":true}));
    assert_eq!(c.retry()["structuredContent"], json!({"outcome":"restarted"}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"idle","checkpointAt":STAMP,"recordCount":0}));
    assert_eq!(f.read("obsidian-state.json"), json!({"enabled":true,"checkpointAt":STAMP,"recordCount":0}));
    assert_eq!(*f.sync.starts.lock().unwrap(), vec![f.vault.clone()]);
}

#[test]
fn retry_start_failure_restores_interruption() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.select(&c);
    f.state(json!({"enabled":true,"interruptedReason":"error","interruptedRetryable":true}));
    *f.sync.fail.lock().unwrap() = true;
    assert_eq!(c.retry()["structuredContent"], json!({"outcome":"failed","reason":"unexpected-failure"}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"interrupted","reason":"vault-access-revoked","retryable":true}));
}

#[test]
fn resume_if_enabled_starts_only_with_eligible_authorization() {
    let f = Scratch::new();
    let c = f.coordinator();
    c.resume_if_enabled();
    f.state(json!({"enabled":true}));
    c.resume_if_enabled();
    f.auth(OTHER, &f.url(), false, None);
    c.resume_if_enabled();
    f.auth(ESTATE, &f.url(), true, None);
    c.resume_if_enabled();
    f.auth(ESTATE, "https://example.com", false, None);
    c.resume_if_enabled();
    assert!(f.sync.starts.lock().unwrap().is_empty());
    f.auth(ESTATE, &f.url(), false, None);
    c.resume_if_enabled();
    assert_eq!(*f.sync.starts.lock().unwrap(), vec![f.vault.clone()]);
    assert_eq!(c.status()["structuredContent"], json!({"state":"idle","checkpointAt":STAMP,"recordCount":0}));
}

#[test]
fn resume_start_failure_marks_interrupted() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.auth(ESTATE, &f.url(), false, None);
    f.state(json!({"enabled":true}));
    *f.sync.fail.lock().unwrap() = true;
    c.resume_if_enabled();
    assert_eq!(c.status()["structuredContent"], json!({"state":"interrupted","reason":"vault-access-revoked","retryable":true}));
}
