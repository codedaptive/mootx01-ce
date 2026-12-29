//! `parse_recall_setting`: `recall-effort` and `candidate-pick`.

use super::{read_long_option, unexpected, Args, Command, UsageError};

/// `recall-effort [VALUE] [--db <value>]` and `candidate-pick [VALUE] [--db
/// <value>]`. A value that is not a flag is the new setting; the command
/// checks it against the allowed values.
pub(super) fn parse_recall_setting(it: &mut Args, cmd: &'static str) -> Result<Command, UsageError> {
    let (mut value, mut db) = (None, None);
    while let Some(a) = it.next() {
        let (a, option_value) = read_long_option(a, it, cmd, &["--db"], &[])?;
        match a {
            "--db" => db = option_value,
            "--help" | "-h" => return Ok(Command::HelpFor(cmd)),
            other if value.is_none() => value = Some(other.to_string()),
            other => return Err(unexpected(other, cmd)),
        }
    }
    Ok(if cmd == "recall-effort" { Command::RecallEffort { value, db } } else { Command::CandidatePick { value, db } })
}
