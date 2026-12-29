//! `parse_enable`: `mootx01 enable <feature>` and its flags.

use super::{read_long_option, unexpected, Args, Command, UsageError};

pub(super) fn parse_enable(it: &mut Args) -> Result<Command, UsageError> {
    // First positional argument is the feature name.
    let feature = match it.next() {
        None => {
            return Err(UsageError(
                "Error: 'enable' requires a feature name: memory-tool, harness-memory.".into(),
            ))
        }
        Some(v) if v == "--help" || v == "-h" => return Ok(Command::HelpFor("enable")),
        Some(v) => v.to_string(),
    };
    let (mut yes, mut ingest_all) = (false, false);
    while let Some(a) = it.next() {
        let (a, _) = read_long_option(a, it, "enable", &[], &["--yes", "--ingest-all"])?;
        match a {
            "--yes" | "-y" => yes = true,
            "--ingest-all" => ingest_all = true,
            "--help" | "-h" => return Ok(Command::HelpFor("enable")),
            other => return Err(unexpected(other, "enable")),
        }
    }
    Ok(Command::Enable { feature, yes, ingest_all })
}

#[cfg(test)]
#[path = "parse_enable_tests.rs"]
mod tests;
