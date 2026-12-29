//! `parse_unlock`: `mootx01 unlock <private|secret>`.

use super::{unexpected, Args, Command, UsageError};

pub(super) fn parse_unlock(it: &mut Args) -> Result<Command, UsageError> {
    // First positional argument is the tier name.
    let tier = match it.next() {
        None => {
            return Err(UsageError(
                "Error: 'unlock' requires a tier: 'private' or 'secret'.".into(),
            ))
        }
        Some(v) if v == "--help" || v == "-h" => return Ok(Command::HelpFor("unlock")),
        Some(v) => {
            let s = v.to_lowercase();
            // Validate early so the error message is at parse time, not dispatch time.
            match s.as_str() {
                "private" | "restricted" | "secret" => {}
                _ => {
                    return Err(UsageError(format!(
                        "Error: unknown tier '{v}'. Use 'private' or 'secret'."
                    )))
                }
            }
            s
        }
    };
    while let Some(a) = it.next() {
        match a.as_str() {
            "--help" | "-h" => return Ok(Command::HelpFor("unlock")),
            other => return Err(unexpected(other, "unlock")),
        }
    }
    Ok(Command::Unlock { tier })
}

#[cfg(test)]
#[path = "parse_unlock_tests.rs"]
mod tests;
