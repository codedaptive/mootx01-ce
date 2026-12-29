//! `parse_uninstall`: the `mootx01 uninstall` flags.

use super::{read_long_option, unexpected, Args, Command, Location, UsageError};

pub(super) fn parse_uninstall(it: &mut Args) -> Result<Command, UsageError> {
    let mut target = None;
    let mut location = None;
    let (mut yes, mut purge) = (false, false);
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(
            a, it, "uninstall", &["--target", "--location"], &["--yes", "--purge"],
        )?;
        match a {
            "--target" => {
                let v = value.unwrap();
                target = Some(v.split(',').map(|s| s.trim().to_string()).collect());
            }
            "--location" => {
                let v = value.unwrap();
                location = Some(match v.as_str() {
                    "global" => Location::Global,
                    "local" => Location::Local,
                    other => {
                        return Err(UsageError(format!(
                            "Error: '--location' must be 'global' or 'local', got '{other}'."
                        )))
                    }
                });
            }
            "--yes" | "-y" => yes = true,
            "--purge" => purge = true,
            "--help" | "-h" => return Ok(Command::HelpFor("uninstall")),
            other => return Err(unexpected(other, "uninstall")),
        }
    }
    Ok(Command::Uninstall {
        target,
        location,
        yes,
        purge,
    })
}

#[cfg(test)]
#[path = "parse_uninstall_tests.rs"]
mod tests;
