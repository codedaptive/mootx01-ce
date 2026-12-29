//! commands/serve_gate_liveness_exit.rs — what a resident `mootx01 serve` does
//! when its request gate dies (S-617 item 2, S-628): `gate_liveness_exit`
//! writes the fatal line to stderr and the platform log and one last-exit
//! report line to stdout, removes the served estate's pid marker, each opened
//! mount's marker and daemon.port, then exits 75 so the service manager restarts the serve.

use std::path::PathBuf;

use crate::core::gate_liveness_exit::{self, Configuration};

/// Installs the serve's gate liveness exit, once, before the transport starts.
/// Returns false when a reporter was already installed.
pub(crate) fn install_serve_gate_liveness_exit(
    served_marker: Option<PathBuf>,
    mount_markers: Vec<Option<PathBuf>>,
    port_file: PathBuf,
) -> bool {
    gate_liveness_exit::install(Configuration {
        host: "mootx01 serve".into(),
        markers: markers(served_marker, mount_markers, Some(port_file)),
    })
}

/// The markers the exit lists for removal (`keep_marker` spares a skipped
/// mount's): the served estate's (`None` when the serve
/// wrote none), then each mount's that has one, in mount order, then the port
/// file.
fn markers(served_marker: Option<PathBuf>, mount_markers: Vec<Option<PathBuf>>, port_file: Option<PathBuf>) -> Vec<PathBuf> {
    served_marker.into_iter().chain(mount_markers.into_iter().flatten()).chain(port_file).collect()
}

#[cfg(test)]
#[path = "serve_gate_liveness_exit_tests.rs"]
mod tests;
