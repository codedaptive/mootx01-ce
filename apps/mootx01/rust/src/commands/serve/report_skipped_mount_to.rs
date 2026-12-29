//! commands/serve/report_skipped_mount_to.rs — `report_skipped_mount_to`, which builds the skipped-mount line once and hands it to two sinks.

use genius_locus_kit::EstateRecord;

use super::known_private_paths::known_private_paths;
use super::mount_recovery_type::MountRecovery;
use super::skipped_mount_line::skipped_mount_line;
use crate::core::platform_log::{redact_private_metadata_with_paths, Level};

/// Builds the skipped-mount line once: `stderr` gets it verbatim, `platform_log`
/// gets it at warning level with private metadata removed (S-223 Q3: paths stay off
/// syslog and the Event Log). The record's own paths (`known_private_paths`), as the
/// typed messages print them, are replaced whole first, so a directory with a space
/// leaves no fragment; then `redact_private_metadata`'s word pass runs. Tests pass
/// recording sinks; `report_skipped_mount` passes stderr and the platform log.
pub(super) fn report_skipped_mount_to(
    name: &str,
    typed: &str,
    recovery: MountRecovery,
    record: Option<&EstateRecord>,
    stderr: &mut dyn FnMut(&str),
    platform_log: &mut dyn FnMut(Level, &str),
) {
    let line = skipped_mount_line(name, typed, recovery);
    stderr(&line);
    let known_paths = record.map(known_private_paths).unwrap_or_default();
    platform_log(Level::Warning, &redact_private_metadata_with_paths(&line, &known_paths));
}
