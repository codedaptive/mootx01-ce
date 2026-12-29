//! commands/serve/report_skipped_mount.rs — `report_skipped_mount`, which reports one skipped mount to stderr and the platform log.

use genius_locus_kit::EstateRecord;

use super::mount_recovery_type::MountRecovery;
use super::report_skipped_mount_to::report_skipped_mount_to;

/// Reports one skipped mount: its line verbatim on stderr and a redacted copy as a
/// warning in the platform log (syslog on Linux, the Application Event Log on
/// Windows, nothing elsewhere). A resident or launchd serve's stderr reaches
/// nobody, so the platform log is where R-301's report is read; per S-223 Q3 that
/// copy carries no path. `record` is the skipped mount's record when the catalog
/// has one; its paths are removed whole from the copy. The write is best effort and
/// never the `serve fatal` path: the serve carries on.
pub(super) fn report_skipped_mount(name: &str, typed: &str, recovery: MountRecovery, record: Option<&EstateRecord>) {
    report_skipped_mount_to(
        name,
        typed,
        recovery,
        record,
        &mut |line| eprintln!("{line}"),
        &mut |level, line| crate::core::platform_log::report_event(level, line),
    );
}
