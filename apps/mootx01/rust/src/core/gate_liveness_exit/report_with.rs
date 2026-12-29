//! core/gate_liveness_exit/report_with.rs — hands the exit off the accept thread.

use std::sync::Arc;

use serving_lib::GateLivenessFailure;

use super::{end, Configuration, Effects};

/// Hands [`end`] off through `effects.hand_off` and returns, so nothing else
/// runs on the calling (accept) thread.
pub fn report_with(failure: GateLivenessFailure, configuration: Configuration, effects: Effects) {
    let hand_off = Arc::clone(&effects.hand_off);
    hand_off(Box::new(move || end(&failure, &configuration, &effects)));
}

#[cfg(test)]
#[path = "report_with_tests.rs"]
mod tests;
