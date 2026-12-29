//! `parse_drain`: the `mootx01 drain` flags.

use super::{read_long_option, unexpected, Args, Command, UsageError};

pub(super) fn parse_drain(it: &mut Args) -> Result<Command, UsageError> {
    let mut db = None;
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(a, it, "drain", &["--db"], &[])?;
        match a {
            "--db" => db = value,
            "--help" | "-h" => return Ok(Command::HelpFor("drain")),
            other => return Err(unexpected(other, "drain")),
        }
    }
    Ok(Command::Drain { db })
}
