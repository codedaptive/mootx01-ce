//! `parse_db`: the `mootx01 db` subcommands and their arguments.

use super::{expect_help_or_end, read_long_option, take_positional, unexpected, Args, Command, DbCommand, UsageError};

pub(super) fn parse_db(it: &mut Args) -> Result<Command, UsageError> {
    let sub = match it.next() {
        None => {
            return Err(UsageError(
                "Error: 'db' requires a subcommand: create, register, unregister, list, open, mount, unmount, delete, set-password.".into(),
            ))
        }
        Some(s) => s.as_str(),
    };
    match sub {
        "create" => {
            let value = match take_positional(it, "db create <name>|<dir>/<name>", "db")? {
                Ok(v) => v,
                Err(help) => return Ok(help),
            };
            // create takes flags, so it parses a flag loop rather than
            // expect_help_or_end: --no-encrypt is the same opt-out shape
            // as `install --no-encrypt`; --no-sensitive-tiers skips the
            // tier-password prompts and leaves unset tiers sealed (ADR-025).
            let (mut no_encrypt, mut no_sensitive_tiers) = (false, false);
            while let Some(a) = it.next() {
                let (a, _) = read_long_option(
                    a, it, "db create", &[], &["--no-encrypt", "--no-sensitive-tiers"],
                )?;
                match a {
                    "--no-encrypt" => no_encrypt = true,
                    "--no-sensitive-tiers" => no_sensitive_tiers = true,
                    "--help" | "-h" => return Ok(Command::HelpFor("db")),
                    other => return Err(unexpected(other, "db create")),
                }
            }
            Ok(Command::Db(DbCommand::Create { value, no_encrypt, no_sensitive_tiers }))
        }
        "register" => {
            let value = match take_positional(it, "db register <name>|<dir>/<name>", "db")? {
                Ok(v) => v,
                Err(help) => return Ok(help),
            };
            if let Some(h) = expect_help_or_end(it, "db")? {
                return Ok(h);
            }
            Ok(Command::Db(DbCommand::Register { value }))
        }
        "unregister" => {
            let name = match take_positional(it, "db unregister <name>", "db")? {
                Ok(v) => v,
                Err(help) => return Ok(help),
            };
            if let Some(h) = expect_help_or_end(it, "db")? {
                return Ok(h);
            }
            Ok(Command::Db(DbCommand::Unregister { name }))
        }
        "list" => {
            if let Some(h) = expect_help_or_end(it, "db")? {
                return Ok(h);
            }
            Ok(Command::Db(DbCommand::List))
        }
        "open" => {
            let name = match take_positional(it, "db open <name>", "db")? {
                Ok(v) => v,
                Err(help) => return Ok(help),
            };
            if let Some(h) = expect_help_or_end(it, "db")? {
                return Ok(h);
            }
            Ok(Command::Db(DbCommand::Open { name }))
        }
        "mount" => {
            let name = match take_positional(it, "db mount <name>", "db")? {
                Ok(v) => v,
                Err(help) => return Ok(help),
            };
            if let Some(h) = expect_help_or_end(it, "db")? {
                return Ok(h);
            }
            Ok(Command::Db(DbCommand::Mount { name }))
        }
        "unmount" => {
            let name = match take_positional(it, "db unmount <name>", "db")? {
                Ok(v) => v,
                Err(help) => return Ok(help),
            };
            if let Some(h) = expect_help_or_end(it, "db")? {
                return Ok(h);
            }
            Ok(Command::Db(DbCommand::Unmount { name }))
        }
        "delete" => {
            let name = match take_positional(it, "db delete <name>", "db")? {
                Ok(v) => v,
                Err(help) => return Ok(help),
            };
            let mut yes = false;
            while let Some(a) = it.next() {
                let (a, _) = read_long_option(a, it, "db delete", &[], &["--yes"])?;
                match a {
                    "--yes" | "-y" => yes = true,
                    other => return Err(unexpected(other, "db delete")),
                }
            }
            Ok(Command::Db(DbCommand::Delete { name, yes }))
        }
        "set-password" => {
            let word = match take_positional(it, "db set-password <restricted|secret>", "db")? {
                Ok(v) => v,
                Err(help) => return Ok(help),
            };
            use aria_mcp::sensitivity_grant_ledger::SensitivityTier;
            let tier = match word.as_str() {
                "restricted" => SensitivityTier::Restricted,
                "secret" => SensitivityTier::Secret,
                other => {
                    return Err(UsageError(format!(
                        "Error: unknown tier '{other}' for 'db set-password'. Expected restricted or secret."
                    )))
                }
            };
            if let Some(h) = expect_help_or_end(it, "db")? {
                return Ok(h);
            }
            Ok(Command::Db(DbCommand::SetPassword { tier }))
        }
        "--help" | "-h" => Ok(Command::HelpFor("db")),
        other => Err(UsageError(format!(
            "Error: unknown db subcommand '{other}'. Expected create, register, unregister, list, open, mount, unmount, delete, set-password."
        ))),
    }
}

#[cfg(test)]
#[path = "parse_db_tests.rs"]
mod tests;
