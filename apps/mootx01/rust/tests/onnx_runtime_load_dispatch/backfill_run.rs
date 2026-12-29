//! Running `mootx01 upgrade --backfill-only` under a deadline.

use std::fs::File;
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use super::staging::Scratch;

/// How long the backfill may run before it is stopped. An empty estate finishes in seconds;
/// the deadline bounds only a run that is stuck.
const RUN_DEADLINE: Duration = Duration::from_secs(120);

/// How often the running command is polled for exit.
const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// The outcome of one run.
pub(super) struct Run {
    /// `None` when the run was still going at `RUN_DEADLINE` and was stopped.
    status: Option<ExitStatus>,
    pub(super) stdout: String,
    pub(super) stderr: String,
}

impl Run {
    /// The status and both streams, for a failure message.
    pub(super) fn describe(&self) -> String {
        let status = match self.status {
            Some(status) => format!("exit {status}"),
            None => format!("still running after {RUN_DEADLINE:?}; stopped"),
        };
        format!("{status}\n--- stdout ---\n{}\n--- stderr ---\n{}", self.stdout, self.stderr)
    }
}

/// Runs `mootx01 upgrade --backfill-only --db <estate>` with HOME and XDG_DATA_HOME at the
/// scratch tree. `ORT_DYLIB_PATH` and `MOOTX01_ENCODER_RUNTIME` are removed, and so is every other
/// `MOOTX01_*` variable a developer's shell may export. Output goes to log files, not pipes.
pub(super) fn run_backfill(scratch: &Scratch, estate: &Path) -> Run {
    let stdout_path = scratch.root.join("backfill.stdout");
    let stderr_path = scratch.root.join("backfill.stderr");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mootx01"));
    cmd.args(["upgrade", "--backfill-only", "--db"])
        .arg(estate)
        .env("HOME", &scratch.home)
        .env("XDG_DATA_HOME", &scratch.data)
        .env_remove("ORT_DYLIB_PATH")
        .env_remove("MOOTX01_ENCODER_RUNTIME")
        .stdin(Stdio::null())
        .stdout(Stdio::from(File::create(&stdout_path).expect("setup: create stdout log")))
        .stderr(Stdio::from(File::create(&stderr_path).expect("setup: create stderr log")));
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MOOTX01_") {
            cmd.env_remove(key);
        }
    }
    let mut child = cmd.spawn().expect("spawn mootx01");
    let deadline = Instant::now() + RUN_DEADLINE;
    let status = loop {
        if let Some(status) = child.try_wait().expect("poll mootx01") {
            break Some(status);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(POLL_INTERVAL);
    };
    Run {
        status,
        stdout: std::fs::read_to_string(&stdout_path).unwrap_or_default(),
        stderr: std::fs::read_to_string(&stderr_path).unwrap_or_default(),
    }
}
