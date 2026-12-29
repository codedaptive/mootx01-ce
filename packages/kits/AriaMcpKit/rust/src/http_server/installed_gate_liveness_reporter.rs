//! [`installed_gate_liveness_reporter`]: reads back the process-wide reporter.

use serving_lib::GateLivenessFailure;

use super::gate_liveness_reporter::GATE_LIVENESS_REPORTER;

/// The installed reporter, or `None` when none has been installed.
pub(crate) fn installed_gate_liveness_reporter() -> Option<fn(GateLivenessFailure)> {
    GATE_LIVENESS_REPORTER.get().copied()
}
