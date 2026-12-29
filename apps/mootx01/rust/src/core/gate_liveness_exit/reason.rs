//! core/gate_liveness_exit/reason.rs — the reason line of a gate liveness exit.

use serving_lib::GateLivenessFailure;

/// The reason line, in whole seconds (truncated), as Swift
/// `ResidentLivenessExit.reason` writes it.
pub fn reason(failure: &GateLivenessFailure) -> String {
    format!(
        "gate-liveness: no request completed for {}s with the request gate full (bound {}s, maxConcurrent {}, maxQueued {})",
        failure.stalled_for.as_secs(),
        failure.bound.as_secs(),
        failure.max_concurrent,
        failure.max_queued,
    )
}

#[cfg(test)]
#[path = "reason_tests.rs"]
mod tests;
