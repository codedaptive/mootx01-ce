//! `parse_dream`: the `mootx01 dream` flags.

use super::{read_long_option, unexpected, Args, Command, UsageError};

pub(super) fn parse_dream(it: &mut Args) -> Result<Command, UsageError> {
    let mut db = None;
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(a, it, "dream", &["--db"], &[])?;
        match a {
            "--db" => db = value,
            "--help" | "-h" => return Ok(Command::HelpFor("dream")),
            other => return Err(unexpected(other, "dream")),
        }
    }
    Ok(Command::Dream { db })
}
