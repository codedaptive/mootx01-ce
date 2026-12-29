//! core/gate_liveness_exit/end.rs — the gate liveness exit's steps, in order.

use serving_lib::GateLivenessFailure;

use super::{last_exit_report, reason, Configuration, Effects};

/// The `moduleDigest` of the last-exit report: Swift's
/// `ProviderSelfReport.moduleDigest()`, embedded at build time from the shared
/// vector file that the Swift test `ProviderModuleDigestVectorTests` holds equal
/// to it. Production Rust does not port the digest's inputs (AriaMcpKit's
/// `FirstPartyAuthProtocol` constants and `CanonicalEncoder`, and the provider
/// wire constants). ASCII whitespace is trimmed at both ends, so an editor's
/// newline cannot change the value; the Swift test trims a wider set, which
/// this hex vector does not reach.
const MODULE_DIGEST: &str = include_str!("provider_module_digest.txt").trim_ascii();

/// Logs the fatal line, writes the last-exit report, removes the markers in
/// order, then terminates with `exit::GATE_LIVENESS`.
pub fn end(failure: &GateLivenessFailure, configuration: &Configuration, effects: &Effects) {
    let reason = reason(failure);
    (effects.log)(&format!(
        "{} fatal: {reason}; exiting {} so launchd restarts it",
        configuration.host,
        crate::exit::GATE_LIVENESS
    ));
    (effects.write_report)(&last_exit_report(&reason, MODULE_DIGEST));
    for marker in &configuration.markers {
        (effects.remove_file)(marker);
    }
    (effects.terminate)(i32::from(crate::exit::GATE_LIVENESS));
}

#[cfg(test)]
#[path = "end_tests.rs"]
mod tests;
