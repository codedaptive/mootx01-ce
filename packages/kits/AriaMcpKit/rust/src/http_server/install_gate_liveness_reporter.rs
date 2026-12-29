//! The process-wide gate-liveness reporter: [`install_gate_liveness_reporter`].

use serving_lib::GateLivenessFailure;

use super::gate_liveness_reporter::GATE_LIVENESS_REPORTER;

/// Installs the process-wide gate-liveness reporter. The first install wins
/// and returns `true`; a later one returns `false` and changes nothing.
pub fn install_gate_liveness_reporter(reporter: fn(GateLivenessFailure)) -> bool {
    GATE_LIVENESS_REPORTER.set(reporter).is_ok()
}
