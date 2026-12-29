//! `parse_preference`: the `mootx01 preference` subcommands, with the flag
//! reader only `preference list` uses.

use super::{read_long_option, unexpected, Args, Command, PreferenceCommand, UsageError};

/// What `preference list`'s flag loop settled on: the estate selector,
/// or a help flag that short-circuits to the command help.
enum PreferenceFlags {
    Db(Option<String>),
    Help,
}

/// Read `preference list`'s flags: `--db` picks the estate using R-218's
/// value rules, `--help`/`-h` asks for help, and anything else is a usage
/// error naming `cmd`. Get and set interleave their own flags and positionals.
fn parse_preference_flags(it: &mut Args, cmd: &str) -> Result<PreferenceFlags, UsageError> {
    let mut db = None;
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(a, it, cmd, &["--db"], &[])?;
        match a {
            "--db" => db = value,
            "--help" | "-h" => return Ok(PreferenceFlags::Help),
            other => return Err(unexpected(other, cmd)),
        }
    }
    Ok(PreferenceFlags::Db(db))
}

/// Parse preference subcommands. Get/set read db and help in any position
/// before `--`, filling key then value from positionals. After `--`, every
/// token is positional; before it, unknown dash-leading tokens are refused
/// except a lone dash. Missing positionals keep the existing usage text.
pub(super) fn parse_preference(it: &mut Args) -> Result<Command, UsageError> {
    let sub = match it.next() {
        None => {
            return Err(UsageError(
                "Error: 'preference' requires a subcommand: list, get, set.".into(),
            ))
        }
        Some(s) => s.as_str(),
    };
    match sub {
        "list" => match parse_preference_flags(it, "preference list")? {
            PreferenceFlags::Help => Ok(Command::HelpFor("preference")),
            PreferenceFlags::Db(db) => Ok(Command::Preference(PreferenceCommand::List { db })),
        },
        "get" | "set" => {
            let cmd = if sub == "get" { "preference get" } else { "preference set" };
            let usage = if sub == "get" { "preference get <key>" } else { "preference set <key> <on|off>" };
            let (mut key, mut value, mut db) = (None, None, None);
            let mut options = true;
            while let Some(a) = it.next() {
                if options {
                    if a == "--" {
                        options = false;
                        continue;
                    }
                    let (a, option_value) = read_long_option(a, it, cmd, &["--db"], &[])?;
                    match a {
                        "--db" => {
                            db = option_value;
                            continue;
                        }
                        "--help" | "-h" => return Ok(Command::HelpFor("preference")),
                        other if other.starts_with('-') && other != "-" => return Err(unexpected(other, cmd)),
                        _ => {}
                    }
                }
                if key.is_none() {
                    key = Some(a.to_string());
                } else if sub == "set" && value.is_none() {
                    value = Some(a.to_string());
                } else {
                    return Err(unexpected(a, cmd));
                }
            }
            let missing = || UsageError(format!("Error: '{usage}' requires a value."));
            let key = key.ok_or_else(missing)?;
            if sub == "get" {
                Ok(Command::Preference(PreferenceCommand::Get { key, db }))
            } else {
                let value = value.ok_or_else(missing)?;
                Ok(Command::Preference(PreferenceCommand::Set { key, value, db }))
            }
        }
        "--help" | "-h" => Ok(Command::HelpFor("preference")),
        other => Err(UsageError(format!(
            "Error: unknown preference subcommand '{other}'. Expected list, get, set."
        ))),
    }
}

#[cfg(test)]
#[path = "parse_preference_tests.rs"]
mod tests;
