//! `parse_reindex`: the `mootx01 reindex` flags; `--lane` is checked against
//! `REINDEX_LANES`.

use super::{read_long_option, unexpected, Args, Command, UsageError, REINDEX_LANES};

pub(super) fn parse_reindex(it: &mut Args) -> Result<Command, UsageError> {
    let mut db = None;
    let mut lane = None;
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(a, it, "reindex", &["--db", "--lane"], &[])?;
        match a {
            "--db" => db = value,
            "--lane" => lane = value,
            "--help" | "-h" => return Ok(Command::HelpFor("reindex")),
            other => return Err(unexpected(other, "reindex")),
        }
    }
    let Some(lane) = lane else {
        return Err(UsageError("Error: 'reindex' requires --lane <keyword>.".into()));
    };
    if !REINDEX_LANES.contains(&lane.as_str()) {
        return Err(UsageError(format!("Error: '--lane' must be keyword, got '{lane}'.")));
    }
    Ok(Command::Reindex { lane, db })
}
