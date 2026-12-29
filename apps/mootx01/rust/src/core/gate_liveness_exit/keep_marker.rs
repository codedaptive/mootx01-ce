//! core/gate_liveness_exit/keep_marker.rs — the markers the gate liveness exit
//! leaves in place: those of mounts the runtime skipped, which never opened.
//! Swift's exit lists only the opened mounts; the Rust serve lists every mount
//! handed to the runtime and keeps each skipped one's marker here.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use aria_mcp::runtime::MountSkipReport;

/// Every marker kept so far, one entry per report that has a marker. The runtime reports skips
/// after the exit is installed, so the record is read when the exit runs.
static KEPT: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// The gate liveness exit leaves the skipped mount's marker in place, since
/// that mount never opened: keeps one listed copy of `report.marker` from
/// removal. Each report with a marker keeps one more copy, so a path kept twice spares two
/// listed copies. A report without a marker keeps nothing.
pub fn keep_marker(report: &MountSkipReport) {
    if let Some(marker) = &report.marker {
        KEPT.lock().unwrap_or_else(PoisonError::into_inner).push(marker.clone());
    }
}

/// The markers kept so far, in the order they were kept.
pub(super) fn kept_markers() -> Vec<PathBuf> {
    KEPT.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

#[cfg(test)]
#[path = "keep_marker_tests.rs"]
mod tests;
