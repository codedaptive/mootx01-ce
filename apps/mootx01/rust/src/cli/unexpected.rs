//! `unexpected`: the usage error for an argument a subcommand does not take.

use super::UsageError;

pub(super) fn unexpected(arg: &str, cmd: &str) -> UsageError {
    UsageError(format!("Error: unexpected argument '{arg}' for '{cmd}'."))
}
