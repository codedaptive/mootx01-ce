use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{ExitStatus, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Instant;

use super::install_run::{
    declare_default_stale_plaintext, install_command, replace_stale_declaration, RUN_DEADLINE, STALE_REPLACED_PREFIX,
};
use super::scratch::{backup_folder, backup_records, snapshot, Scratch};

// ── Refusals: a `db.key` install cannot use is not replaced from its backup ──

/// What one default `install` run left behind: its exit status, whether the
/// helper ended it at the stale-replaced line, and everything it wrote.
pub(super) struct InstallRun {
    /// The run's exit status. When the helper ended the run, this is the signal
    /// the helper sent, so it is not a status the run chose.
    pub(super) status: ExitStatus,
    /// True when the run printed the stale-replaced line and the helper killed it.
    /// A run that refuses exits by itself and leaves this false.
    pub(super) stopped_at_stale_line: bool,
    /// The stdout lines the run printed before it ended or was stopped.
    pub(super) stdout: Vec<String>,
    /// Everything the run wrote to stderr.
    pub(super) stderr: String,
}

/// Runs the default `install` against the stale plaintext declaration until the
/// run exits by itself or prints the stale-replaced line, whichever comes first.
/// Unlike `install_until`, a refusing run is expected to exit, so its exit status
/// is returned for the caller to assert. A run that prints the stale line is
/// killed there, and `stopped_at_stale_line` says so. A run that does neither
/// within `RUN_DEADLINE` fails the test.
pub(super) fn install_to_exit_or_stale_line(scratch: &Scratch) -> InstallRun {
    let args = ["install", "--target", "claude-code", "--yes"];
    let stderr_path = scratch.root.join("install-stderr.txt");
    let stderr_file = std::fs::File::create(&stderr_path).expect("setup: create the stderr capture");
    let mut child = install_command(scratch, &args)
        .stdout(Stdio::piped())
        .stderr(Stdio::from(stderr_file))
        .spawn()
        .expect("spawn mootx01");
    let stdout = child.stdout.take().expect("piped stdout");
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    let mut seen = Vec::new();
    let mut stopped_at_stale_line = false;
    let deadline = Instant::now() + RUN_DEADLINE;
    loop {
        match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(line) => {
                let stale = line.starts_with(STALE_REPLACED_PREFIX);
                seen.push(line);
                if stale {
                    stopped_at_stale_line = true;
                    break;
                }
            }
            // The run closed its stdout: it has exited, or is about to.
            Err(RecvTimeoutError::Disconnected) => break,
            Err(RecvTimeoutError::Timeout) => {
                let _ = child.kill();
                let _ = child.wait();
                panic!("install neither exited nor printed the stale line within {RUN_DEADLINE:?}:\n{seen:#?}");
            }
        }
    }
    if stopped_at_stale_line {
        let _ = child.kill();
    }
    let status = child.wait().expect("wait for mootx01 install");
    let stderr = std::fs::read_to_string(&stderr_path).unwrap_or_default();
    InstallRun { status, stopped_at_stale_line, stdout: seen, stderr }
}

pub(super) fn stale_declaration_beside_a_differing_key(scratch: &Scratch) -> (Vec<u8>, Vec<u8>, BTreeMap<PathBuf, Option<Vec<u8>>>) {
    declare_default_stale_plaintext(scratch);
    replace_stale_declaration(scratch);
    let saved = std::fs::read(scratch.default_key_path()).expect("setup: read the backed-up key");
    let records = snapshot(&backup_folder(scratch));
    let differing: Vec<u8> = saved.iter().map(|byte| byte ^ 0xff).collect();
    std::fs::write(scratch.default_key_path(), &differing).expect("setup: write a differing db.key");
    declare_default_stale_plaintext(scratch);
    assert_eq!(backup_records(scratch), 1, "setup: only the backup record survives");
    assert_eq!(differing.len(), 32, "setup: the differing key is a valid 32-byte key");
    (saved, differing, records)
}
