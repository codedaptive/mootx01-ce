//! core/gate_liveness_exit/report.rs — the installed gate liveness reporter.

use serving_lib::GateLivenessFailure;

use super::installed_configuration::CONFIGURATION;
use super::keep_marker::kept_markers;
use super::markers_to_remove::markers_to_remove;
use super::report_with::report_with;
use super::{Configuration, Effects};

/// The reporter AriaMcpKit calls on its accept thread: runs the exit with the
/// installed configuration and the real effects. The kept markers (those of
/// mounts the runtime skipped, read now since skips are reported after install)
/// are left in place. Nothing is installed: does nothing.
pub fn report(failure: GateLivenessFailure) {
    if let Some(configuration) = CONFIGURATION.get() {
        let configuration = Configuration {
            markers: markers_to_remove(&configuration.markers, &kept_markers()),
            ..configuration.clone()
        };
        report_with(failure, configuration, Effects::production());
    }
}
