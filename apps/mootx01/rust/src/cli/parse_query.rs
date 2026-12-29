//! `parse_query`: the `mootx01 query` verb, flags and tool arguments.

use super::{read_long_option, Args, Command, UsageError};

pub(super) fn parse_query(it: &mut Args) -> Result<Command, UsageError> {
    let verb = match it.next() {
        None => {
            return Err(UsageError(
                "Error: 'query' requires a verb, e.g. 'mootx01 query drawer_recall'.".into(),
            ))
        }
        Some(v) if v == "--help" || v == "-h" => return Ok(Command::HelpFor("query")),
        Some(v) => v.to_string(),
    };
    let (mut db, mut json) = (None, false);
    let mut args = Vec::new();
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(a, it, "query", &["--db"], &["--json"])?;
        match a {
            "--db" => db = value,
            "--json" => json = true,
            "--help" | "-h" => return Ok(Command::HelpFor("query")),
            // After a `--` every token is a tool argument, `--db` and
            // `--json` included; the separator
            // itself is dropped. The shared vector
            // Tests/Fixtures/query_tool_arguments.json pins this mapping.
            "--" => {
                args.extend(it.by_ref().map(|rest| rest.to_string()));
                break;
            }
            // Other args pass through as --key value tool arguments.
            other => args.push(other.to_string()),
        }
    }
    Ok(Command::Query { verb, db, json, args })
}

#[cfg(test)]
#[path = "parse_query_tests.rs"]
mod tests;
