//! commands/report_runtime_skipped_mount_with.rs — what `serve` does with each
//! mount the runtime skips: keeps the skip report for the gate liveness exit,
//! then writes its redacted platform-log copy.

use aria_mcp::runtime::MountSkipReport;

use crate::core::platform_log::Level;
use super::serve::report_runtime_skipped_mount_to;

/// Hands the skip report to `keep` (the gate liveness exit's kept markers), then writes
/// its platform-log copy through [`report_runtime_skipped_mount_to`].
pub(super) fn report_runtime_skipped_mount_with(
    report: &MountSkipReport,
    private_paths: &[String],
    keep: &mut dyn FnMut(&MountSkipReport),
    platform_log: &mut dyn FnMut(Level, &str),
) {
    keep(report);
    report_runtime_skipped_mount_to(&report.line, private_paths, platform_log);
}

#[cfg(test)]
#[path = "report_runtime_skipped_mount_with_tests.rs"]
mod tests;
