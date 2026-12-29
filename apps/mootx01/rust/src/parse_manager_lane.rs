//! `mootx01 manager-lane <setup>`: the subcommand selector and its parser,
//! a child of cli.rs (wired there by `#[path]`).

use super::{Args, Command, UsageError};

/// `mootx01 manager-lane` subcommand selector.
#[derive(Debug, Clone, PartialEq)]
pub enum ManagerLaneSub {
    /// `manager-lane setup`: open a manager lane setup window and show its
    /// code on the controlling terminal. Run again to reset the password.
    Setup,
}

/// Parse `mootx01 manager-lane setup`. `setup` takes no arguments;
/// `--help` / `-h` after either word is the help page.
pub(super) fn parse_manager_lane(it: &mut Args) -> Result<Command, UsageError> {
    match it.next().map(String::as_str) {
        None => Err(UsageError(
            "Error: 'manager-lane' requires a subcommand: setup.\n\n\
             Use 'mootx01 manager-lane --help' for usage."
                .into(),
        )),
        Some("--help" | "-h") => Ok(Command::HelpFor("manager-lane")),
        Some("setup") => match it.next().map(String::as_str) {
            None => Ok(Command::ManagerLane { sub: ManagerLaneSub::Setup }),
            Some("--help" | "-h") => Ok(Command::HelpFor("manager-lane")),
            Some(other) => Err(UsageError(format!("Error: unexpected argument '{other}' for 'manager-lane setup'."))),
        },
        Some(other) => Err(UsageError(format!("Error: unknown 'manager-lane' subcommand '{other}'. Use: setup"))),
    }
}

#[cfg(test)] #[path = "parse_manager_lane_tests.rs"] mod tests;
