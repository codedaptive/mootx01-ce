// `ServeChild`: the real `moot-mgr serve` process the real-binary tests drive, and the
// control token they give it. The socket path comes from `common::control_socket_path`.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::{Duration, Instant};

/// Control token for the real binary: 32 characters, over the 16-character
/// minimum the HTTP control surface honours.
#[cfg(unix)]
const SERVE_TOKEN: &str = "0123456789abcdef0123456789abcdef";

/// The HTTP port in the serving line, `moot-mgr: resident host serving (HTTP :N)`.
#[cfg(unix)]
fn port_in_serving_line(line: &str) -> Option<u16> {
    let after = line.split("HTTP :").nth(1)?;
    after.chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()
}

/// The real `moot-mgr serve` process, with its stderr read on a thread so a
/// start that never prints the serving line cannot block the test. Dropping it
/// kills and reaps the process and removes its control socket.
#[cfg(unix)]
pub(crate) struct ServeChild {
    child: Child,
    lines: mpsc::Receiver<String>,
    pub(crate) transcript: String,
    socket: String,
}

#[cfg(unix)]
impl ServeChild {
    /// Spawn `moot-mgr serve` with HOME at `home`. The variables are the ones
    /// `ResidentHostConfig::from_environment` reads. `XDG_DATA_HOME` and the
    /// estates-directory override are removed, so the paths resolve under HOME.
    /// The HTTP port is 0, so the OS picks a free one.
    pub(crate) fn spawn(home: &Path, socket: &str) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_moot-mgr"))
            .arg("serve")
            .env("HOME", home)
            .env_remove("XDG_DATA_HOME")
            .env_remove("MOOT_MGR_ESTATES_DIR")
            .env("MOOT_MGR_HTTP_PORT", "0")
            .env("MOOT_MGR_CONTROL_SOCKET", socket)
            .env("MOOT_MGR_CONTROL_TOKEN", SERVE_TOKEN)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn the moot-mgr binary");
        let stderr = child.stderr.take().expect("stderr is piped");
        let (tx, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        ServeChild {
            child,
            lines,
            transcript: String::new(),
            socket: socket.to_string(),
        }
    }

    /// Wait up to `limit` for the serving line and return the bound HTTP port.
    /// Panics with the stderr transcript when the process exits first, or when
    /// the line does not arrive in time.
    pub(crate) fn wait_until_serving(&mut self, limit: Duration) -> u16 {
        let deadline = Instant::now() + limit;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(remaining) {
                Ok(line) => {
                    self.transcript.push_str(&line);
                    self.transcript.push('\n');
                    if line.starts_with("moot-mgr: resident host serving") {
                        return port_in_serving_line(&line)
                            .unwrap_or_else(|| panic!("no port in the serving line: {line}"));
                    }
                }
                Err(RecvTimeoutError::Disconnected) => {
                    let status = self.child.wait().ok();
                    panic!(
                        "moot-mgr exited before it served (status {status:?}). stderr:\n{}",
                        self.transcript
                    );
                }
                Err(RecvTimeoutError::Timeout) => panic!(
                    "moot-mgr did not print its serving line within {limit:?}. stderr so far:\n{}",
                    self.transcript
                ),
            }
        }
    }

    /// Kill and reap the process, then remove its control socket. Safe to call
    /// more than once.
    pub(crate) fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_file(&self.socket);
    }
}

#[cfg(unix)]
impl Drop for ServeChild {
    fn drop(&mut self) {
        self.stop();
    }
}

