//! `parse_botlink`: the `mootx01 botlink` subcommands, with the option reader
//! only `ping` and `list` use.

use super::{parse_botlink_call, parse_botlink_rpc, read_long_option, Args, BotLinkSub, Command, UsageError};

/// Parse `mootx01 botlink <ping|list|call|rpc> [--http <url>] [--db <name>]`.
///
/// Subcommand is the first token; missing or unknown → UsageError (exit 64).
/// "botlink --help" → HelpFor("botlink").
///
/// - ping / list: accept only --http, --db, --help; any other token → UsageError.
/// - call: REQUIRED first positional verb (missing → UsageError); then --args,
///   --http, --db, --help are recognized; EVERY other token (flags and
///   positionals alike, in order) is collected verbatim into kv. kv tokens are
///   NOT validated at parse time.
/// - rpc: optional single positional frame; --http/--db/--help; a second
///   positional or unknown flag → UsageError.
pub(super) fn parse_botlink(it: &mut Args) -> Result<Command, UsageError> {
    let sub_str = match it.next() {
        None => return Err(UsageError(
            "Error: 'botlink' requires a subcommand: ping, list, call, rpc.\n\n\
             Use 'mootx01 botlink --help' for usage.".into()
        )),
        Some(s) if s == "--help" || s == "-h" => return Ok(Command::HelpFor("botlink")),
        Some(s) => s.as_str(),
    };

    match sub_str {
        "ping" => {
            match parse_botlink_simple_options(it, "botlink ping", "botlink ping")? {
                BotLinkSimpleOptions::Help(page) => Ok(Command::HelpFor(page)),
                BotLinkSimpleOptions::Options { http, db } => {
                    Ok(Command::BotLink { sub: BotLinkSub::Ping, http, db })
                }
            }
        }
        "list" => {
            match parse_botlink_simple_options(it, "botlink list", "botlink list")? {
                BotLinkSimpleOptions::Help(page) => Ok(Command::HelpFor(page)),
                BotLinkSimpleOptions::Options { http, db } => {
                    Ok(Command::BotLink { sub: BotLinkSub::List, http, db })
                }
            }
        }
        "call" => parse_botlink_call(it),
        "rpc" => parse_botlink_rpc(it),
        other => {
            // --help is honoured ahead of unknown-subcommand validation. Consume the
            // remaining tokens; if any is --help or -h, return the generic botlink help
            // page rather than erroring. `mootx01 botlink install --help` must exit 0.
            let remaining: Vec<&String> = it.collect();
            if remaining.iter().any(|t| *t == "--help" || *t == "-h") {
                return Ok(Command::HelpFor("botlink"));
            }
            Err(UsageError(format!(
                "Error: unknown 'botlink' subcommand '{other}'. Use: ping | list | call | rpc"
            )))
        }
    }
}

/// Result of parsing `--http` / `--db` / `--help` for the `ping` and `list`
/// subcommands. `Help` carries the HelpFor page key for the specific subcommand
/// (e.g. "botlink ping") so per-subcommand help is returned.
/// `Options` carries the parsed flags otherwise.
enum BotLinkSimpleOptions {
    Options { http: Option<String>, db: Option<String> },
    Help(&'static str),
}

/// Parse --http / --db / --help for ping and list. Returns
/// Ok(BotLinkSimpleOptions::Help(help_page)) on --help, where help_page is the
/// per-subcommand HelpFor key (e.g. "botlink ping"). Any unrecognized token →
/// UsageError.
fn parse_botlink_simple_options(
    it: &mut Args,
    cmd: &'static str,
    help_page: &'static str,
) -> Result<BotLinkSimpleOptions, UsageError> {
    let (mut http, mut db) = (None, None);
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(a, it, cmd, &["--http", "--db"], &[])?;
        match a {
            "--http" => http = value,
            "--db" => db = value,
            "--help" | "-h" => return Ok(BotLinkSimpleOptions::Help(help_page)),
            other => return Err(UsageError(format!(
                "Error: unexpected argument '{other}' for '{cmd}'."
            ))),
        }
    }
    Ok(BotLinkSimpleOptions::Options { http, db })
}

#[cfg(test)]
#[path = "parse_botlink_tests.rs"]
mod tests;
