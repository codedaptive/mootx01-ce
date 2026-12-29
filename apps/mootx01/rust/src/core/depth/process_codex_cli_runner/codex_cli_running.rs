//! `CodexCliRunning` for `ProcessCodexCliRunner`: run `codex` with null stdin, a drained pipe and a deadline.

use super::ProcessCodexCliRunner;
use crate::core::depth::CodexCliRunning;

impl CodexCliRunning for ProcessCodexCliRunner {
    fn run(&self, args: &[&str]) -> Option<String> {
        use std::io::Read;
        use std::process::{Command, Stdio};
        let mut child = Command::new("codex").args(args)
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null())
            .spawn().ok()?;
        let stdout = child.stdout.take()?;
        // Drain concurrently so list output cannot fill the pipe and deadlock.
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let result = stdout.take(4 * 1024 * 1024 + 1).read_to_end(&mut bytes);
            let output = if result.is_ok() && bytes.len() <= 4 * 1024 * 1024 {
                String::from_utf8(bytes).ok()
            } else { None };
            let _ = sender.send(output);
        });
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    return if status.success() { receiver.recv_timeout(std::time::Duration::from_secs(2)).ok().flatten() } else { None };
                }
                Ok(None) if std::time::Instant::now() < deadline =>
                    std::thread::sleep(std::time::Duration::from_millis(100)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
            }
        }
    }
}
