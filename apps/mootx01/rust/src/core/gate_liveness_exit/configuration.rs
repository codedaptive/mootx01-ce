//! core/gate_liveness_exit/configuration.rs — what one resident host does when
//! its request gate dies: the name its fatal line carries and the marker files
//! it removes before exit.

use std::path::PathBuf;

/// One host's gate liveness exit: its name in the fatal line and the markers
/// it removes.
#[derive(Clone, Debug, PartialEq)]
pub struct Configuration {
    /// The host's name, the fatal line's prefix.
    pub host: String,
    /// The marker files the host holds (the serve's estate.pid, each mount's
    /// marker and daemon.port), removed before exit, in order, except those kept with
    /// `keep_marker`. The exit skips
    /// the host's own cleanup, so a file left here would name a dead resident.
    pub markers: Vec<PathBuf>,
}
