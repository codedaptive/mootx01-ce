//! `take_positional`: take a positional where a flag is never a valid value.

use super::{unexpected, Args, Command, UsageError};

/// Take a positional such as an estate name, where a flag is never a valid
/// value. `--help` / `-h` in that position yields `HelpFor(help_for)`, any
/// other dash-prefixed token is an error, and a missing token reports
/// `usage`. Without this, `db create --help` took the flag as the name and
/// provisioned an estate called `--help` in the product data directory.
pub(super) fn take_positional(
    it: &mut Args,
    usage: &str,
    help_for: &'static str,
) -> Result<Result<String, Command>, UsageError> {
    match it.next() {
        None => Err(UsageError(format!("Error: '{usage}' requires a value."))),
        Some(a) if a == "--help" || a == "-h" => Ok(Err(Command::HelpFor(help_for))),
        Some(a) if a.starts_with('-') => Err(unexpected(a, usage)),
        Some(a) => Ok(Ok(a.to_string())),
    }
}
