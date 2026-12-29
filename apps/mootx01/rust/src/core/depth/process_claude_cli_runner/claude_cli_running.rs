//! `ClaudeCliRunning` for `ProcessClaudeCliRunner`: run `claude` with null stdin and a deadline.

use super::ProcessClaudeCliRunner;
use crate::core::depth::ClaudeCliRunning;

impl ClaudeCliRunning for ProcessClaudeCliRunner {
    fn run(&self, args: &[&str]) -> bool {
        // Resolve the claude binary from known install locations before
        // falling back to unqualified PATH lookup (#10). A malicious binary
        // named "claude" earlier in PATH could be executed otherwise.
        let home_claude = std::env::var("HOME")
            .map(|h| std::path::PathBuf::from(h).join(".claude/local/claude"))
            .unwrap_or_default();
        let candidates = [
            std::path::PathBuf::from("/usr/local/bin/claude"),
            home_claude,
        ];
        let bin = candidates
            .iter()
            .find(|p| p.is_file())
            .cloned()
            .unwrap_or_else(|| std::path::PathBuf::from("claude"));
        // stdin is EXPLICITLY nulled and the run is bounded by a deadline.
        // Both are load-bearing: with the installer's stdout/stderr as the
        // only visible output, a `claude` that decides to prompt (first-run
        // onboarding, consent, an update question) would otherwise read from
        // the inherited terminal with its question invisible — the install
        // appears to hang forever with no prompt on screen. Nulled stdin turns
        // any prompt into immediate EOF; the deadline catches non-prompt
        // stalls (network, lock). Both surface as `false`, which callers
        // treat exactly like a nonzero exit: print the run-it-yourself
        // fallback and continue the install.
        let mut child = match std::process::Command::new(bin)
            .args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => return false,
        };
        // 60s: `claude plugin update` normally finishes in seconds; this
        // leaves room for a slow network fetch while guaranteeing return.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            match child.try_wait() {
                Ok(Some(status)) => return status.success(),
                Ok(None) if std::time::Instant::now() >= deadline => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return false;
                }
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(200)),
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return false;
                }
            }
        }
    }
}
