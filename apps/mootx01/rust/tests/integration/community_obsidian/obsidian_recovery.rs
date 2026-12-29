//! `CommunityObsidianCoordinator`'s retry and resume_if_enabled.
//!
//! Integration group: it reads and writes obsidian-authorization.json and
//! obsidian-state.json in a temporary layout directory with a vault folder.

use mootx01_cli::test_support::community::obsidian::Scratch;
use serde_json::json;

#[test]
fn retry_after_a_failed_enable_restarts() {
    let s = Scratch::new();
    let c = s.coordinator();
    c.select_vault(s.url().as_bytes(), "Notes");
    *s.sync.fail.lock().unwrap() = true;
    assert_eq!(c.enable()["structuredContent"], json!({"outcome":"failed", "reason":"unexpected-failure"}));
    *s.sync.fail.lock().unwrap() = false;
    assert_eq!(c.retry()["structuredContent"], json!({"outcome":"restarted"}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"idle", "checkpointAt":"2025-11-16T13:33:20.000Z", "recordCount":0}));
}

#[test]
fn resume_starts_without_clearing_a_persisted_interruption() {
    let s = Scratch::new();
    let c = s.coordinator();
    c.select_vault(s.url().as_bytes(), "Notes");
    s.write("obsidian-state.json", json!({"enabled":true, "interruptedReason":"terminal", "interruptedRetryable":false}));
    c.resume_if_enabled();
    assert_eq!(s.sync.starts.lock().unwrap().len(), 1);
    assert_eq!(c.status()["structuredContent"], json!({"state":"interrupted", "reason":"terminal", "retryable":false,
                                                       "checkpointAt":"2025-11-16T13:33:20.000Z", "recordCount":0}));
}
