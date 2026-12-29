//! `ResidentMarker`'s file text, parse, read, write and liveness check.

use std::path::Path;

use super::process_start_token::process_start_token;
use super::ResidentMarker;

impl ResidentMarker {
    /// The marker for this process, bound on `port`.
    pub fn current(port: u16) -> Self {
        let pid = std::process::id();
        Self { pid, start_token: process_start_token(pid), port: Some(port) }
    }

    /// The file text: one value per line, a trailing newline, the token and
    /// port lines present only when known.
    pub fn file_text(&self) -> String {
        let mut text = format!("{}\n", self.pid);
        if let Some(token) = self.start_token {
            text.push_str(&format!("{token}\n"));
            if let Some(port) = self.port {
                text.push_str(&format!("{port}\n"));
            }
        }
        text
    }

    /// Parse marker text; None when the first line is not a positive pid.
    pub fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines().map(str::trim);
        let pid: u32 = lines.next()?.parse().ok().filter(|p| *p > 0)?;
        let start_token = lines.next().and_then(|l| l.parse::<u64>().ok());
        let port = lines.next().and_then(|l| l.parse::<u16>().ok()).filter(|p| *p > 0);
        Some(Self { pid, start_token, port })
    }

    /// The marker at `path`; None when absent or unparseable.
    pub fn read(path: &Path) -> Option<Self> {
        std::fs::read_to_string(path).ok().and_then(|t| Self::parse(&t))
    }

    /// Write the marker.
    pub fn write(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, self.file_text())
    }

    /// True when the marker names a live resident other than this process:
    /// the marker carries a start token, the pid is a live mootx01 process
    /// (`upgrade::is_live_mootx01`), and that process started at the token's
    /// instant. A marker with the pid line alone cannot be proven to name its
    /// writer, because the operating system reuses pids, so it is stale
    /// whatever process holds the pid. The next resident open rewrites it
    /// with a token. A token that cannot be read for the live process is
    /// likewise a mismatch.
    pub fn names_live_resident(&self) -> bool {
        let Some(token) = self.start_token else { return false };
        if self.pid == std::process::id() || self.pid > i32::MAX as u32 {
            return false;
        }
        if !crate::commands::upgrade::is_live_mootx01(self.pid as i32) {
            return false;
        }
        process_start_token(self.pid) == Some(token)
    }
}

#[cfg(test)]
#[path = "methods_tests.rs"]
mod tests;
