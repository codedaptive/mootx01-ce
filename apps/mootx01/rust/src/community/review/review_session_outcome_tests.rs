// codechi:test rit
//! Review-session outcome envelope and skipped count.

use crate::community::review::review_session_outcome::ReviewSessionOutcome;
use serde_json::json;

#[test]
fn session_emits_skipped_count_and_outcome() {
    let outcome = ReviewSessionOutcome::Session { session: json!({"id":"ce11cbd5-eced-5338-abc5-e4c3cf7a9e59","kind":"morning","generatedAt":"2026-08-23T09:00:00.000Z","sourceEstateState":"sha256:e3b0c44298fc1c149afbf4c8996fb924:0","sections":[],"actions":[],"duplicateGroups":[],"completionStatus":{"state":"inProgress"}}), skipped_count: 2 };
    let result = outcome.to_json();
    assert_eq!(result["structuredContent"], json!({"outcome":"session","skippedCount":2,"session":{"id":"ce11cbd5-eced-5338-abc5-e4c3cf7a9e59","kind":"morning","generatedAt":"2026-08-23T09:00:00.000Z","sourceEstateState":"sha256:e3b0c44298fc1c149afbf4c8996fb924:0","sections":[],"actions":[],"duplicateGroups":[],"completionStatus":{"state":"inProgress"}}}));
}

#[test]
fn skipped_count_is_not_nested_in_session() {
    let outcome = ReviewSessionOutcome::Session { session: json!({"id":"ce11cbd5-eced-5338-abc5-e4c3cf7a9e59","kind":"morning","generatedAt":"2026-08-23T09:00:00.000Z","sourceEstateState":"sha256:e3b0c44298fc1c149afbf4c8996fb924:0","sections":[],"actions":[],"duplicateGroups":[],"completionStatus":{"state":"inProgress"}}), skipped_count: 2 };
    let result = outcome.to_json();
    let session = result["structuredContent"]["session"].as_object().unwrap();
    assert!(!session.contains_key("skippedCount"));
}

#[test]
fn zero_skipped_count_is_present() {
    let outcome = ReviewSessionOutcome::Session { session: json!({"id":"ce11cbd5-eced-5338-abc5-e4c3cf7a9e59","kind":"morning","generatedAt":"2026-08-23T09:00:00.000Z","sourceEstateState":"sha256:e3b0c44298fc1c149afbf4c8996fb924:0","sections":[],"actions":[],"duplicateGroups":[],"completionStatus":{"state":"inProgress"}}), skipped_count: 0 };
    let result = outcome.to_json();
    assert_eq!(result["structuredContent"]["skippedCount"], 0);
}

#[test]
fn blocked_outcome_has_no_skipped_count() {
    let outcome = ReviewSessionOutcome::Blocked { reason: "daemon-blocked".into() };
    let result = outcome.to_json();
    assert_eq!(result["structuredContent"], json!({"outcome":"blocked","reason":"daemon-blocked"}));
}
