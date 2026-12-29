//! `parse_botlink_rpc`: `mootx01 botlink rpc [frame]`.

use super::{read_long_option, Args, BotLinkSub, Command, UsageError};

pub(super) fn parse_botlink_rpc(it: &mut Args) -> Result<Command, UsageError> {
    let (mut http, mut db) = (None, None);
    let mut frame: Option<String> = None;
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(a, it, "botlink rpc", &["--http", "--db"], &[])?;
        match a {
            "--http" => http = value,
            "--db" => db = value,
            "--help" | "-h" => return Ok(Command::HelpFor("botlink rpc")),
            other if other.starts_with("--") => return Err(UsageError(format!(
                "Error: unexpected argument '{other}' for 'botlink rpc'."
            ))),
            other => {
                // First positional is the frame; a second positional is a usage error.
                if frame.is_some() {
                    return Err(UsageError(format!(
                        "Error: unexpected argument '{other}' for 'botlink rpc' (frame already given)."
                    )));
                }
                frame = Some(other.to_string());
            }
        }
    }
    Ok(Command::BotLink { sub: BotLinkSub::Rpc { frame }, http, db })
}

#[cfg(test)]
#[path = "parse_botlink_rpc_tests.rs"]
mod tests;
