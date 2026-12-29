// codechi:test zit
use super::can_retry;
use crate::obsidian::{ObsidianStatus, RetryDecision};

/// Retry is permitted from interrupted{retryable: true}.
///
/// The only state that permits retry is interrupted with retryable==true.
#[test]
fn c6_u1_retry_permitted_from_interrupted_retryable() {
    let status = ObsidianStatus::Interrupted {
        reason: "vault-access-revoked".to_string(),
        retryable: true,
        pending_count: None,
        total_count: None,
        checkpoint_at: None,
        record_count: None,
    };
    assert_eq!(can_retry(&status), RetryDecision::Permitted);
}

/// Retry refused from interrupted{retryable: false}.
///
/// A terminal interruption (e.g. corrupted state) cannot be retried.
#[test]
fn c6_u2_retry_refused_from_interrupted_non_retryable() {
    let status = ObsidianStatus::Interrupted {
        reason: "internal-error".to_string(),
        retryable: false,
        pending_count: None,
        total_count: None,
        checkpoint_at: None,
        record_count: None,
    };
    assert_eq!(can_retry(&status), RetryDecision::Refused {
        reason: "sync-not-retryable".to_string(),
    });
}

/// Retry refused from failed{retryable: false} (terminal failure).
#[test]
fn c6_u3_retry_refused_from_failed_non_retryable() {
    let status = ObsidianStatus::Failed {
        reason: "internal-error".to_string(),
        retryable: false,
        checkpoint_at: None,
        record_count: None,
    };
    assert_eq!(can_retry(&status), RetryDecision::Refused {
        reason: "sync-not-retryable".to_string(),
    });
}

/// Retry refused from idle (not an error state).
///
/// Retry is a no-op for any non-interrupted state.
#[test]
fn c6_u4_retry_refused_from_idle() {
    let status = ObsidianStatus::Idle {
        checkpoint_at: Some("2026-08-23T14:00:00Z".to_string()),
        record_count: Some(5),
    };
    assert_eq!(can_retry(&status), RetryDecision::Refused {
        reason: "sync-not-retryable".to_string(),
    });
}

/// Retry refused from paused (service disabled — cannot auto-retry).
#[test]
fn c6_u5_retry_refused_from_paused() {
    let status = ObsidianStatus::Paused {
        checkpoint_at: None,
        record_count: None,
    };
    assert_eq!(can_retry(&status), RetryDecision::Refused {
        reason: "sync-not-retryable".to_string(),
    });
}

/// Retry refused from blocked (structural precondition unmet).
#[test]
fn c6_u6_retry_refused_from_blocked() {
    let status = ObsidianStatus::Blocked {
        reason: "vault-authorization-missing".to_string(),
        checkpoint_at: None,
        record_count: None,
    };
    assert_eq!(can_retry(&status), RetryDecision::Refused {
        reason: "sync-not-retryable".to_string(),
    });
}
