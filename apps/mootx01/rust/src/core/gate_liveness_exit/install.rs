//! core/gate_liveness_exit/install.rs — registers the gate liveness reporter.

use super::installed_configuration::CONFIGURATION;
use super::report::report;
use super::Configuration;

/// Registers [`report`] as AriaMcpKit's gate liveness reporter, carrying
/// `configuration`. The first install wins, for the configuration as for
/// AriaMcpKit's reporter, so a later install does not change what an installed
/// reporter does. Returns AriaMcpKit's answer: false when a reporter was
/// already installed.
pub fn install(configuration: Configuration) -> bool {
    // A refused set leaves the first configuration in place, as intended.
    let _ = CONFIGURATION.set(configuration);
    aria_mcp::http_server::install_gate_liveness_reporter(report)
}
