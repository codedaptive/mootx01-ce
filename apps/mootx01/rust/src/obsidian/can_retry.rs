//! `can_retry`: whether the current status permits a retry.

use super::{ObsidianStatus, RetryDecision};

/// Evaluate whether the current status permits a retry.
///
/// Only `interrupted{retryable: true}` returns `Permitted`. Every other state —
/// including `interrupted{retryable: false}` and `failed` — returns `Refused`.
/// Every refusal carries the reason `sync-not-retryable`.
pub fn can_retry(status: &ObsidianStatus) -> RetryDecision {
    match status {
        ObsidianStatus::Interrupted { retryable: true, .. } => RetryDecision::Permitted,
        _ => RetryDecision::Refused {
            reason: "sync-not-retryable".to_string(),
        },
    }
}

#[cfg(test)]
#[path = "can_retry_tests.rs"]
mod tests;
