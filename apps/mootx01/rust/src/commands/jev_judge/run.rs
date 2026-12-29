//! commands/jev_judge/run.rs — `run`, the `mootx01 jev-judge` entry point, with
//! the argument checks, key read and estate open only it uses.

use std::io::BufRead;
use std::process::ExitCode;

use genius_locus_kit::estate_preference_table::JevJudgeSettingError;

use super::render::render;
use super::unreadable::UNREADABLE;
use crate::commands::wall_now_millis::wall_now_millis;
use crate::exit;

/// Run the command. Exit 0 with the line on stdout, or 1 with the reason on
/// stderr.
pub fn run(judge: Option<String>, key_stdin: bool, clear_key: bool, allow_plaintext_key: bool, db: Option<String>) -> ExitCode {
    // On a terminal the key is typed with echo off, so it never lands in the
    // scrollback; piped input is read as it comes.
    let mut read = || -> Result<String, String> {
        if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
            crate::core::unlock_authority::read_password_line("TypeSafe API key: ")
                .map_err(|_| "the Jev key could not be read from the terminal".to_string())
        } else {
            read_key_line(&mut std::io::stdin().lock())
        }
    };
    match output(judge.as_deref(), key_stdin, clear_key, allow_plaintext_key, db.as_deref(), &mut read) {
        Ok(text) => {
            println!("{text}");
            ExitCode::from(exit::OK)
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(exit::FAILURE)
        }
    }
}

/// Check the arguments, read the key from `input` when `--key-stdin` is given,
/// then apply the change to the estate `db` names (or the active estate).
/// Every check runs before the key is read or the estate opened.
pub(super) fn output(judge: Option<&str>, key_stdin: bool, clear_key: bool, allow_plaintext_key: bool, db: Option<&str>,
          read: &mut dyn FnMut() -> Result<String, String>) -> Result<String, String> {
    if let Some(judge) = judge {
        if judge != "on" && judge != "off" { return Err(JevJudgeSettingError::UnknownSwitch.to_string()); }
    }
    if key_stdin && clear_key { return Err(JevJudgeSettingError::KeyAndClear.to_string()); }
    let key = if key_stdin { Some(checked_key(read()?)?) } else { None };
    let provisioned = crate::commands::preference::estate_path("jev-judge", db)?;
    let estate = crate::commands::preference::open_estate(&provisioned.path)?;
    let table = estate.coordinator.preference_table(&estate.handle).map_err(|_| UNREADABLE.to_string())?;
    render(judge, key.as_deref(), clear_key, allow_plaintext_key, &table, wall_now_millis())
}

/// One line of `input` without its line ending. Its content never reaches an
/// error.
pub(super) fn read_key_line(input: &mut impl BufRead) -> Result<String, String> {
    let mut line = String::new();
    input.read_line(&mut line).map_err(|_| "the Jev key could not be read from standard input".to_string())?;
    let line = line.strip_suffix('\n').unwrap_or(&line);
    Ok(line.strip_suffix('\r').unwrap_or(line).to_string())
}

/// `line` as the key; an empty or blank line is the empty-key refusal.
fn checked_key(line: String) -> Result<String, String> {
    if line.trim().is_empty() { return Err(JevJudgeSettingError::EmptyKey.to_string()); }
    Ok(line)
}
