//! commands/serve/report_runtime_skipped_mount_to.rs — `report_runtime_skipped_mount_to`, the runtime skip's platform-log copy.

use crate::core::platform_log::{redact_private_metadata_with_paths, Level};

/// Writes only the runtime skip's platform-log copy: one warning, with known paths
/// replaced whole longest first and then path-shaped words redacted. The runtime
/// owns the stderr line, including provenance and canonical estate UUID formatting.
pub(in crate::commands) fn report_runtime_skipped_mount_to(
    line: &str,
    private_paths: &[String],
    platform_log: &mut dyn FnMut(Level, &str),
) {
    platform_log(Level::Warning, &redact_private_metadata_with_paths(line, private_paths));
}
