use crate::backend::{BackendCommand, BackendError, RawMcpBackend};
use crate::{read_bounded_line, BoundedLine, BACKEND_REPLY_MAX_BYTES};
use std::io::{BufReader, Write};
use std::process::{Command, Stdio};

impl RawMcpBackend {
    /// Launches the backend process from its command string and returns the ready
    /// forwarder. The string is parsed by `BackendCommand::parse` before anything is
    /// spawned, so a parse error fails the start without launching a process.
    pub fn start(name: &str, command: &str) -> Result<RawMcpBackend, BackendError> {
        let parsed = BackendCommand::parse(command)
            .map_err(|e| BackendError::Message(format!("backend {name}: {e}")))?;

        let mut cmd = Command::new(&parsed.program);
        cmd.args(&parsed.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            // The backend's own stderr passes through to the bridge's stderr, which
            // is the diagnostics channel (never stdout, the JSON-RPC channel).
            .stderr(Stdio::inherit());
        for (k, v) in &parsed.env {
            cmd.env(k, v);
        }

        let mut child = cmd
            .spawn()
            .map_err(|e| BackendError::Message(format!("spawn backend {name}: {e}")))?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| BackendError::Message(format!("backend {name} has no stdin")))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| BackendError::Message(format!("backend {name} has no stdout")))?;

        Ok(RawMcpBackend {
            name: name.to_string(),
            child,
            stdin,
            stdout: BufReader::new(stdout),
        })
    }

    /// Sends one already-serialized JSON-RPC message (a request with an id) and
    /// returns the backend's response line verbatim. Blocking, ordered: one
    /// request → one response on the single transport.
    pub fn send_and_receive(&mut self, message: &str) -> Result<String, BackendError> {
        self.stdin
            .write_all(message.as_bytes())
            .and_then(|_| self.stdin.write_all(b"\n"))
            .and_then(|_| self.stdin.flush())
            .map_err(|e| BackendError::Message(format!("write to {}: {e}", self.name)))?;
        self.read_line()
    }

    /// Sends a JSON-RPC notification (no id, no response expected). The error holds
    /// the transport detail alone; the caller names the backend it failed for.
    pub fn send_notification(&mut self, message: &str) -> Result<(), BackendError> {
        self.stdin
            .write_all(message.as_bytes())
            .and_then(|_| self.stdin.write_all(b"\n"))
            .and_then(|_| self.stdin.flush())
            .map_err(|e| BackendError::Message(e.to_string()))
    }

    /// Reads one non-empty reply, bounding its raw bytes before stripping CR/LF.
    /// An oversized reply is drained so the next exchange stays in step. If EOF
    /// ends that drain, the backend has closed its stream instead.
    fn read_line(&mut self) -> Result<String, BackendError> {
        loop {
            let line = match read_bounded_line(&mut self.stdout, BACKEND_REPLY_MAX_BYTES)
                .map_err(|e| BackendError::Message(format!("read {}: {e}", self.name)))?
            {
                BoundedLine::Eof | BoundedLine::OverCap { terminated: false } => {
                    return Err(BackendError::Message(format!("backend {} closed its stream", self.name)));
                }
                BoundedLine::OverCap { terminated: true } => {
                    return Err(BackendError::ReplyTooLarge { backend_name: self.name.clone() });
                }
                BoundedLine::NotUtf8 => {
                    return Err(BackendError::Message(format!(
                        "read {}: stream did not contain valid UTF-8", self.name
                    )));
                }
                BoundedLine::Line(line) => line,
            };
            let trimmed = line.trim_end_matches(['\r', '\n']);
            if trimmed.is_empty() {
                continue;
            }
            return Ok(trimmed.to_string());
        }
    }

    /// Tears the backend down. Safe to call more than once: kill and wait errors
    /// are ignored.
    pub fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(all(test, unix))]
mod raw_mcp_backend_impl_tests;
