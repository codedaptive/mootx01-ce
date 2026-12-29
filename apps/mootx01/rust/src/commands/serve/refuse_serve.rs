//! commands/serve/refuse_serve.rs — `refuse_serve`, which prints and reports one serve refusal.

use std::process::ExitCode;

use crate::exit;

/// Prints one serve refusal on stderr, reports it to the platform log as the other
/// serve refusals are, and returns the failure exit code. `kind` is the platform-log
/// reason; `message` is the line printed. `estate` names the estate, when one is at issue.
pub(super) fn refuse_serve(kind: &str, message: &str, estate: Option<&str>) -> ExitCode {
    crate::core::platform_log::report_estate_fatal(kind, estate);
    eprintln!("{message}");
    ExitCode::from(exit::FAILURE)
}
