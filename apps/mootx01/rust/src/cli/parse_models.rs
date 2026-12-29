//! `parse_models`: the `mootx01 models` subcommands.

use std::path::Path;

use super::{read_long_option, unexpected, Args, Command, ModelsCommand, UsageError};

pub(super) fn parse_models(it: &mut Args) -> Result<Command, UsageError> {
    match it.next().map(String::as_str) {
        None => Err(UsageError("Error: 'models' requires a subcommand: install or ort-library.".into())),
        Some("--help") | Some("-h") => Ok(Command::HelpFor("models")),
        Some("install") => {
            let (mut id, mut defaults, mut manifest, mut db) = (None, false, None, None);
            while let Some(a) = it.next() {
                let (a, value) = read_long_option(
                    a, it, "models install", &["--manifest", "--db"], &["--defaults"],
                )?;
                match a {
                    "--defaults" => defaults = true,
                    "--manifest" => manifest = value,
                    "--db" => db = value,
                    "--help" | "-h" => return Ok(Command::HelpFor("models")),
                    other if !other.starts_with('-') && id.is_none() => id = Some(other.to_string()),
                    other => return Err(unexpected(other, "models install")),
                }
            }
            if id.is_some() == defaults {
                return Err(UsageError("Error: 'models install' takes one package id, or --defaults.".into()));
            }
            Ok(Command::Models(ModelsCommand::Install { id, manifest, db }))
        }
        Some("ort-library") => parse_ort_library(it),
        Some(other) => Err(UsageError(format!("Error: unknown models subcommand '{other}'. Expected install or ort-library."))),
    }
}

fn parse_ort_library(it: &mut Args) -> Result<Command, UsageError> {
    match (it.next().map(String::as_str), it.next()) {
        (Some("--help") | Some("-h"), None) => Ok(Command::HelpFor("models")),
        (Some(path), None) if Path::new(path).is_absolute() =>
            Ok(Command::Models(ModelsCommand::OrtLibrary { path: path.to_string() })),
        (Some(path), None) => Err(UsageError(format!("Error: 'models ort-library' takes an absolute path; '{path}' is not one."))),
        _ => Err(UsageError("Error: 'models ort-library' takes exactly one absolute path.".into())),
    }
}
