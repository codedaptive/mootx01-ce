//! The process-wide mount-skip reporter: its install, and the report each
//! skipped mount in `run_mounted_with` goes through.

use super::MountSkipReport;

/// The process-wide skip reporter, installed by `install_mount_skip_reporter`.
static MOUNT_SKIP_REPORTER: std::sync::Mutex<Option<fn(&MountSkipReport)>> = std::sync::Mutex::new(None);

/// Installs the process-wide mount-skip reporter; a later install replaces an
/// earlier one. `run_mounted_with` calls it once per skipped mount, after
/// printing the report's `line` to stderr, with that report. It is never
/// called for a fatal refusal (a posture refusal or a default estate that
/// cannot open).
///
/// The report's `line` is the stderr line verbatim: paths are included and
/// only a command-line mount's connection password is already redacted. A
/// reporter that writes to a platform log must log at Warning level and keep
/// `MountSkipReport`'s log-privacy split: `line` and `marker` private or
/// redacted, `reason` and `estate_uuid` free to log in the clear. The consuming host must
/// install that reporter; the kit installs none.
pub fn install_mount_skip_reporter(reporter: fn(&MountSkipReport)) {
    let mut slot = MOUNT_SKIP_REPORTER.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    *slot = Some(reporter);
}

/// Prints a skipped mount's `line` to stderr, then hands the same report to
/// the installed reporter, if any.
pub(super) fn report_mount_skip(report: &MountSkipReport) {
    eprintln!("{}", report.line);
    let reporter = *MOUNT_SKIP_REPORTER.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(reporter) = reporter {
        reporter(report);
    }
}
