//! `parse_botlink_call`: `mootx01 botlink call <verb>` and its tail.

use super::{read_long_option, Args, BotLinkSub, Command, UsageError};

pub(super) fn parse_botlink_call(it: &mut Args) -> Result<Command, UsageError> {
    // verb is the first token; must be present and must not start with "--".
    let verb = match it.next() {
        None => return Err(UsageError(
            "Error: 'botlink call' requires a verb, e.g. 'mootx01 botlink call memory_search'.".into()
        )),
        Some(v) if v == "--help" || v == "-h" => return Ok(Command::HelpFor("botlink call")),
        Some(v) if v.starts_with("--") => return Err(UsageError(format!(
            "Error: 'botlink call' requires a verb before flags, got '{v}'."
        ))),
        Some(v) => v.to_string(),
    };
    let (mut http, mut db, mut args_json) = (None, None, None);
    let mut kv: Vec<String> = Vec::new();
    // Before "--", consume recognized flags; collect every other token
    // verbatim into kv without validation.
    while let Some(a) = it.next() {
        if a == "--" {
            kv.push(a.to_string());
            kv.extend(it.cloned());
            break;
        }
        let (a, value) = read_long_option(a, it, "botlink call", &["--http", "--db", "--args"], &[])?;
        match a {
            "--http" => http = value,
            "--db" => db = value,
            "--args" => args_json = value,
            "--help" | "-h" => return Ok(Command::HelpFor("botlink call")),
            other => {
                // Unrecognized flag or positional: collect verbatim into kv.
                kv.push(other.to_string());
                // If this was a flag (starts with "--"), also peek and collect
                // its value if it does not itself start with "--".
                if other.starts_with("--") {
                    if let Some(next) = it.peek() {
                        if !next.starts_with("--") {
                            kv.push(it.next().unwrap().to_string());
                        }
                    }
                }
            }
        }
    }
    Ok(Command::BotLink { sub: BotLinkSub::Call { verb, args_json, kv }, http, db })
}

#[cfg(test)]
#[path = "parse_botlink_call_tests.rs"]
mod tests;
