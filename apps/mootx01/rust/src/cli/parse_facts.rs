//! `parse_facts`: the `mootx01 facts` subcommands.

use super::{read_long_option, unexpected, Args, Command, FactsCommand, UsageError};

/// `facts floor [VALUE] [--db <value>]`. A value that is not a flag is the new
/// floor, including a negative number (the range check refuses it as a floor);
/// at most one value.
pub(super) fn parse_facts(it: &mut Args) -> Result<Command, UsageError> {
    match it.next().map(String::as_str) {
        None => Err(UsageError("Error: 'facts' requires a subcommand: floor.".into())),
        Some("--help") | Some("-h") => Ok(Command::HelpFor("facts")),
        Some("floor") => {
            let (mut value, mut db) = (None, None);
            while let Some(a) = it.next() {
                let after_terminator = value.as_deref() == Some("--");
                let (a, option_value) = if after_terminator {
                    (a.as_str(), None)
                } else {
                    read_long_option(a, it, "facts floor", &["--db"], &[])?
                };
                match a {
                    "--db" if !after_terminator => db = option_value,
                    "--help" | "-h" if !after_terminator => return Ok(Command::HelpFor("facts")),
                    other if value.is_none() => value = Some(other.to_string()),
                    other => return Err(unexpected(other, "facts floor")),
                }
            }
            Ok(Command::Facts(FactsCommand::Floor { value, db }))
        }
        Some(other) => Err(UsageError(format!("Error: unknown facts subcommand '{other}'. Expected floor."))),
    }
}
