//! `parse_upgrade`: the `mootx01 upgrade` flags.

use super::{read_long_option, unexpected, Args, Command, UsageError};

pub(super) fn parse_upgrade(it: &mut Args) -> Result<Command, UsageError> {
    let mut from = None;
    let mut db = None;
    let (mut check, mut yes, mut no_restart, mut converge_only, mut backfill_only) =
        (false, false, false, false, false);
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(
            a, it, "upgrade", &["--from", "--db"],
            &["--check", "--yes", "--no-restart", "--converge-only", "--backfill-only"],
        )?;
        match a {
            "--from" => from = value,
            "--db" => db = value,
            "--check" => check = true,
            "--yes" => yes = true,
            "--no-restart" => no_restart = true,
            // Internal, deliberately absent from `upgrade --help`: the upgrade
            // re-executes the binary it just installed with this flag so the
            // convergence steps run the NEW code. See `upgrade::run`.
            "--converge-only" => converge_only = true,
            // Estate-only convergence for scripted and benchmark estates: run
            // only the estate migration steps against the selected estate,
            // then exit. No network, no service manager, no prompts.
            "--backfill-only" => backfill_only = true,
            "--help" | "-h" => return Ok(Command::HelpFor("upgrade")),
            other => return Err(unexpected(other, "upgrade")),
        }
    }
    Ok(Command::Upgrade { from, db, check, yes, no_restart, converge_only, backfill_only })
}

#[cfg(test)]
#[path = "parse_upgrade_tests.rs"]
mod tests;
