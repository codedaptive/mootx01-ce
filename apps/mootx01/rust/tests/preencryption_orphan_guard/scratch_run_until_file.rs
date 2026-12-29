//! The run of a `mootx01` serve that keeps running, stopped once a wanted file appears.

use std::fs::File;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

use super::refusal::Run;
use super::scratch::{Scratch, POLL_INTERVAL};
use super::tree::entry_exists;

/// How long a serve that is expected to keep running may take to open its good mount
/// before it is stopped and reported as not carrying on. A resident's start took about
/// 23 s on a loaded machine, so `RUN_DEADLINE` would leave too little margin; this is
/// the limit `SERVE_LIMIT` in `tests/integration/multi_estate_mount/serve_runs.rs` gives the same wait.
const SERVE_START_DEADLINE: Duration = Duration::from_secs(60);

impl Scratch {
    /// Runs a `mootx01` that is expected to keep running, until `wanted` exists on disk
    /// or the run exits or reaches `SERVE_START_DEADLINE`, then stops it. Returns whether
    /// `wanted` appeared while the run was still going, and the run's output. The
    /// resident-start lock is held throughout, so this serve starts alone.
    pub(super) fn run_until_file(&self, label: &str, args: &[&str], wanted: &Path) -> (bool, Run) {
        let _resident = crate::scratch::resident_start();
        let stdout_path = self.root.join(format!("{label}.stdout"));
        let stderr_path = self.root.join(format!("{label}.stderr"));
        let mut child = self
            .command(args)
            .stdout(Stdio::from(File::create(&stdout_path).expect("setup: create stdout log")))
            .stderr(Stdio::from(File::create(&stderr_path).expect("setup: create stderr log")))
            .spawn()
            .expect("spawn mootx01");
        let deadline = Instant::now() + SERVE_START_DEADLINE;
        let found = loop {
            if entry_exists(wanted) {
                break true;
            }
            if Instant::now() >= deadline || matches!(child.try_wait(), Ok(Some(_))) {
                break false;
            }
            std::thread::sleep(POLL_INTERVAL);
        };
        let _ = child.kill();
        let status = child.wait().ok();
        let run = Run {
            status: if found { None } else { status },
            stdout: std::fs::read_to_string(&stdout_path).unwrap_or_default(),
            stderr: std::fs::read_to_string(&stderr_path).unwrap_or_default(),
        };
        (found, run)
    }
}
