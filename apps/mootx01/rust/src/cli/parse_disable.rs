//! `parse_disable`: `mootx01 disable <feature>` and its flags.

use super::{read_long_option, unexpected, Args, Command, UsageError};

pub(super) fn parse_disable(it: &mut Args) -> Result<Command, UsageError> {
    // First positional argument is the feature name.
    let feature = match it.next() {
        None => {
            return Err(UsageError(
                "Error: 'disable' requires a feature name: memory-tool, harness-memory.".into(),
            ))
        }
        Some(v) if v == "--help" || v == "-h" => return Ok(Command::HelpFor("disable")),
        Some(v) => v.to_string(),
    };
    let (mut yes, mut restore_all, mut no_restore) = (false, false, false);
    while let Some(a) = it.next() {
        let (a, _) = read_long_option(
            a, it, "disable", &[], &["--yes", "--restore-all", "--no-restore"],
        )?;
        match a {
            "--yes" | "-y" => yes = true,
            "--restore-all" => {
                if no_restore {
                    return Err(UsageError(
                        "Error: '--restore-all' and '--no-restore' are mutually exclusive.".into(),
                    ));
                }
                restore_all = true;
            }
            "--no-restore" => {
                if restore_all {
                    return Err(UsageError(
                        "Error: '--restore-all' and '--no-restore' are mutually exclusive.".into(),
                    ));
                }
                no_restore = true;
            }
            "--help" | "-h" => return Ok(Command::HelpFor("disable")),
            other => return Err(unexpected(other, "disable")),
        }
    }
    Ok(Command::Disable { feature, yes, restore_all, no_restore })
}

#[cfg(test)]
#[path = "parse_disable_tests.rs"]
mod tests;
