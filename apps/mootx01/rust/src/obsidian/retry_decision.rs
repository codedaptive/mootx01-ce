//! `RetryDecision`: the outcome of a retry check.

/// Classification of a retry decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetryDecision {
    /// Retry is permitted — the caller may attempt to resume sync.
    Permitted,
    /// Retry is refused — the current state is not retryable.
    ///
    /// Reason is the contract error code (e.g. "sync-not-retryable").
    Refused { reason: String },
}
