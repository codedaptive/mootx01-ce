//! commands/serve/report_runtime_skipped_mount.rs — `report_runtime_skipped_mount`, the reporter `run` hands the runtime for a mount it skips.

use aria_mcp::runtime::MountSkipReport;

use super::runtime_mount_private_paths::RUNTIME_MOUNT_PRIVATE_PATHS;
use crate::commands::report_runtime_skipped_mount_with::report_runtime_skipped_mount_with;

/// The runtime has already printed the report's line to stderr. Snapshot the current
/// serve's paths under the lock, then release it before writing the warning. Also
/// keeps the skipped mount's marker for the gate liveness exit: the mount never
/// opened, and Swift's exit lists only the opened mounts.
pub(super) fn report_runtime_skipped_mount(report: &MountSkipReport) {
    let private_paths = RUNTIME_MOUNT_PRIVATE_PATHS.read().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
    report_runtime_skipped_mount_with(
        report,
        &private_paths,
        &mut |report| crate::core::gate_liveness_exit::keep_marker(report),
        &mut |level, text| crate::core::platform_log::report_event(level, text),
    );
}
