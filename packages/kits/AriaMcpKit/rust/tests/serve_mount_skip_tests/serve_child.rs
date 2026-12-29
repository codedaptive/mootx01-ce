//! The parent's handle on a spawned child: it spawns the child test binary,
//! reads the child's stderr through a channel with a hard deadline, and answers
//! what the child printed.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

use aria_mcp::estate_posture::EstatePosture;
use uuid::Uuid;

use crate::scratch;
use scratch::ScratchDir;

use super::support::{BANNER, CHILD_CASE_KEY, CHILD_ENTERED, CHILD_ROOT_KEY, DIGEST_PREFIX, FIXTURE_PREFIX, REPORTED_PREFIX};

/// The HTTP transport's first stderr line, printed once the listener is bound
/// (`rust/src/http_server.rs`, `run_http_loop`). It is printed with the literal
/// prefix `aria-mcp:` whatever the banner.
const LISTENING_PREFIX: &str = "aria-mcp: HTTP listening on 127.0.0.1:";

/// The text every skip line carries between its name and its message.
const SKIP_MARKER: &str = "' skipped: ";

/// How long the parent waits for the listening line or for the child to exit. The
/// child opens two or three SQLite estates (seconds each in a debug build) before it
/// binds; a refused serve exits sooner.
const CHILD_TIMEOUT: Duration = Duration::from_secs(120);

// MARK: - Parent

/// A spawned child, killed and reaped when dropped so a failed assertion never
/// leaves a serving process behind.
pub(crate) struct ServeChild {
    child: Child,
    lines: Receiver<String>,
    /// Every stderr line received so far, in order.
    pub(crate) stderr: Vec<String>,
}

impl Drop for ServeChild {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What the child did first: bound the transport, or closed stderr (exited).
pub(crate) enum Outcome {
    Listening(u16),
    Exited,
}

impl ServeChild {
    /// Spawns the child for `case` with `home` as its scratch root. `http` sets
    /// `MOOTX01_HTTP_PORT=0`; otherwise the variable is removed (stdio).
    pub(crate) fn spawn(case: &str, home: &ScratchDir, http: bool) -> Self {
        let exe = std::env::current_exe().expect("current test binary");
        let mut command = Command::new(exe);
        command
            .args(["--exact", "serve_mount_skip_tests::child::serve_mount_skip_child", "--nocapture", "--test-threads=1"])
            .env(CHILD_CASE_KEY, case)
            .env(CHILD_ROOT_KEY, home.path())
            .env_remove(EstatePosture::ENVIRONMENT_KEY)
            .env("HOME", home.path())
            .env("TMPDIR", home.path())
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("XDG_CACHE_HOME", home.join("cache"))
            .env("USERPROFILE", home.path())
            .env("LOCALAPPDATA", home.join("AppData").join("Local"))
            .env("APPDATA", home.join("AppData").join("Roaming"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        if http {
            command.env("MOOTX01_HTTP_PORT", "0");
        } else {
            command.env_remove("MOOTX01_HTTP_PORT");
        }
        let mut child = command.spawn().expect("spawn child test binary");
        let stderr = child.stderr.take().expect("child stderr");
        let (sender, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        ServeChild { child, lines, stderr: Vec::new() }
    }

    /// Reads stderr lines until the listening line arrives or stderr closes, within
    /// `CHILD_TIMEOUT`.
    pub(crate) fn first_outcome(&mut self) -> Outcome {
        let deadline = Instant::now() + CHILD_TIMEOUT;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            match self.lines.recv_timeout(remaining) {
                Ok(line) => {
                    let port = line.strip_prefix(LISTENING_PREFIX).map(|rest| {
                        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
                        digits.parse::<u16>().expect("the listening line carries a port")
                    });
                    self.stderr.push(line);
                    if let Some(port) = port {
                        return Outcome::Listening(port);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return Outcome::Exited,
                Err(RecvTimeoutError::Timeout) => panic!(
                    "the serve child neither listened nor exited within {CHILD_TIMEOUT:?}; stderr:\n{}",
                    self.stderr_text()
                ),
            }
        }
    }

    /// The digest the child printed for `label` before it served.
    pub(super) fn digest(&self, label: &str) -> String {
        let prefix = format!("{DIGEST_PREFIX}{label} ");
        self.stderr
            .iter()
            .find_map(|line| line.strip_prefix(&prefix))
            .unwrap_or_else(|| panic!("the child must print digest {label}; stderr:\n{}", self.stderr_text()))
            .to_owned()
    }

    /// Kills the serving child and reaps it, so every connection it held is closed.
    pub(super) fn stop(&mut self) {
        let _ = self.child.kill();
        self.child.wait().expect("reap the child");
    }

    /// The exit status, once stderr has closed.
    pub(super) fn exit_status(&mut self) -> ExitStatus {
        self.child.wait().expect("reap the child")
    }

    pub(crate) fn stderr_text(&self) -> String {
        self.stderr.join("\n")
    }

    /// The UUID the child printed for fixture `label`.
    pub(crate) fn fixture(&self, label: &str) -> Uuid {
        let prefix = format!("{FIXTURE_PREFIX}{label} ");
        let text = self
            .stderr
            .iter()
            .find_map(|line| line.strip_prefix(&prefix))
            .unwrap_or_else(|| panic!("the child must print fixture {label}; stderr:\n{}", self.stderr_text()));
        Uuid::parse_str(text).expect("a fixture line carries a UUID")
    }

    /// Every skip line the child printed, in order.
    pub(crate) fn skip_lines(&self) -> Vec<String> {
        let prefix = format!("{BANNER} serve: mount '");
        self.stderr
            .iter()
            .filter(|line| line.starts_with(&prefix) && line.contains(SKIP_MARKER))
            .cloned()
            .collect()
    }

    /// Every line the child's skip reporter received, in order.
    pub(super) fn reported_lines(&self) -> Vec<String> {
        self.stderr.iter().filter_map(|line| line.strip_prefix(REPORTED_PREFIX)).map(str::to_owned).collect()
    }

    /// Asserts that the skip reporter received exactly the skip lines stderr
    /// carried, in the same order, and that there is at least one.
    pub(super) fn assert_reported_equals_skip_lines(&self) {
        let skips = self.skip_lines();
        assert!(!skips.is_empty(), "the case must skip a mount; stderr:\n{}", self.stderr_text());
        assert_eq!(
            self.reported_lines(),
            skips,
            "the reporter must receive each skip line exactly as stderr carries it; stderr:\n{}",
            self.stderr_text()
        );
    }

    /// Asserts that the skip reporter received nothing.
    pub(super) fn assert_nothing_reported(&self) {
        assert_eq!(
            self.reported_lines(),
            Vec::<String>::new(),
            "a fatal refusal must not reach the skip reporter; stderr:\n{}",
            self.stderr_text()
        );
    }

    pub(super) fn assert_entered(&self) {
        assert!(
            self.stderr.iter().any(|line| line == CHILD_ENTERED),
            "the exact filter must enter the child body; stderr:\n{}",
            self.stderr_text()
        );
    }
}
