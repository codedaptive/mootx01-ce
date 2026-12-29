//! `expect_help_or_end`: consume `--help` or require the end of argv.

use super::{Args, Command, UsageError};

/// Consume `--help` (→ Ok(Some(HelpFor))) or require end-of-args (→ Ok(None)).
pub(super) fn expect_help_or_end(
    it: &mut Args,
    cmd: &'static str,
) -> Result<Option<Command>, UsageError> {
    match it.next() {
        None => Ok(None),
        Some(a) if a == "--help" || a == "-h" => Ok(Some(Command::HelpFor(cmd))),
        Some(a) => Err(UsageError(format!(
            "Error: unexpected argument '{a}' for '{cmd}'."
        ))),
    }
}
