//! `parse_jev_judge`: the `mootx01 jev-judge` flags.

use super::{read_long_option, unexpected, Args, Command, UsageError};

/// `jev-judge [on|off] [--key-stdin] [--clear-key] [--allow-plaintext-key]
/// [--db <value>]`. A value that is not a flag is the switch; the command
/// checks it is on or off.
pub(super) fn parse_jev_judge(it: &mut Args) -> Result<Command, UsageError> {
    let (mut judge, mut key_stdin, mut clear_key, mut allow_plaintext_key, mut db) = (None, false, false, false, None);
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(
            a, it, "jev-judge", &["--db"], &["--key-stdin", "--clear-key", "--allow-plaintext-key"],
        )?;
        match a {
            "--db" => db = value,
            "--key-stdin" => key_stdin = true,
            "--clear-key" => clear_key = true,
            "--allow-plaintext-key" => allow_plaintext_key = true,
            "--help" | "-h" => return Ok(Command::HelpFor("jev-judge")),
            other if judge.is_none() => judge = Some(other.to_string()),
            other => return Err(unexpected(other, "jev-judge")),
        }
    }
    Ok(Command::JevJudge { judge, key_stdin, clear_key, allow_plaintext_key, db })
}
