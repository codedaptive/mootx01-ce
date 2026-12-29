//! The arguments every release-path curl starts with.

use std::process::Command;

use super::CURL_TIMEOUTS;

/// The arguments every release-path curl starts with, as the models fetch's:
/// `-q` first, so the user's ~/.curlrc is not read and cannot turn off TLS
/// verification or the scheme pins; https only, redirects included
/// (`--proto =https --proto-redir =https`); then `CURL_TIMEOUTS`.
pub(super) fn release_curl() -> Command {
    let mut cmd = Command::new("curl");
    cmd.args(["-q", "--proto", "=https", "--proto-redir", "=https", "-fsSL"]).args(CURL_TIMEOUTS);
    cmd
}

#[cfg(test)]
#[path = "release_curl_tests.rs"]
mod tests;
