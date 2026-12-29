//! `parse_proxy`: the `mootx01 proxy` flags.

use super::{read_long_option, unexpected, Args, Command, UsageError};

pub(super) fn parse_proxy(it: &mut Args) -> Result<Command, UsageError> {
    let mut daemon_url = None;
    while let Some(a) = it.next() {
        let (a, value) = read_long_option(a, it, "proxy", &["--daemon-url"], &[])?;
        match a {
            "--daemon-url" => daemon_url = value,
            "--help" | "-h" => return Ok(Command::HelpFor("proxy")),
            other => return Err(unexpected(other, "proxy")),
        }
    }
    Ok(Command::Proxy { daemon_url })
}
