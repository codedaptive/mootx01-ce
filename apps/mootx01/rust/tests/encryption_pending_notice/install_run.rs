//! Stopped `install` runs against the default estate: the declaration they make
//! plaintext and the stale replacement they stop at.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use super::scratch::Scratch;

/// The stdout line `install --no-encrypt` prints once it has recorded the
/// plaintext choice. The install tests stop their runs at this line.
const DISABLED_PREFIX: &str = "Estate encryption: DISABLED";

/// The stdout line the default `install` prints once it has replaced a stale
/// plaintext declaration. The install tests stop their runs at this line.
pub(super) const STALE_REPLACED_PREFIX: &str = "Estate encryption: a stale plaintext declaration was replaced";

/// How long one stopped install run may take to print its stop line.
pub(super) const RUN_DEADLINE: Duration = Duration::from_secs(60);

/// The `mootx01 <args>` command with HOME and XDG_DATA_HOME at the scratch tree,
/// as `run` sets them, with stdout and stderr left to the caller. The install
/// runs in the gate files are stopped early, so they use this directly rather than `run`,
/// which waits for the process to end; the convergence-route repair gate uses it
/// to set PATH and CODEX_HOME on top.
pub(super) fn install_command(scratch: &Scratch, args: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mootx01"));
    cmd.args(args)
        .env("HOME", &scratch.home)
        .env("XDG_DATA_HOME", &scratch.data)
        .stdin(Stdio::null());
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MOOTX01_") {
            cmd.env_remove(key);
        }
    }
    cmd
}

/// Runs `mootx01 <args>` until a stdout line starts with `until`, then stops it.
/// `install` goes on past its posture lines to a model step that may use the
/// network, so a run cannot be waited for. Returns the stdout lines seen and
/// everything the run wrote to stderr. Stderr goes to a file, not a pipe, so it
/// can be read once the run is stopped.
///
/// The helper asserts the stop line appeared. A run that ends or stalls before
/// it fails with its output, rather than passing on an empty capture.
fn install_until(scratch: &Scratch, args: &[&str], until: &str) -> (Vec<String>, String) {
    let stderr_path = scratch.root.join("install-stderr.txt");
    let stderr_file = std::fs::File::create(&stderr_path).expect("setup: create the stderr capture");
    let mut child = install_command(scratch, args)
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
    let deadline = Instant::now() + RUN_DEADLINE;
    while let Ok(line) = receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
        let stop = line.starts_with(until);
        seen.push(line);
        if stop {
            break;
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    let stderr_text = std::fs::read_to_string(&stderr_path).unwrap_or_default();
    assert!(
        seen.iter().any(|line| line.starts_with(until)),
        "the run must print a line starting with {until:?}:\n{seen:#?}\nstderr:\n{stderr_text}"
    );
    (seen, stderr_text)
}

pub(super) fn declare_default_stale_plaintext(scratch: &Scratch) {
    std::fs::create_dir_all(scratch.default_estate_dir()).expect("setup: create the default estate directory");
    install_until(
        scratch,
        &["install", "--no-encrypt", "--target", "claude-code", "--yes"],
        DISABLED_PREFIX,
    );
    super::estate_setup::restamp_default_plaintext_at_v118(scratch);
}

/// Runs the default `install` against the plaintext declaration until it reports
/// the stale replacement, and returns what the run wrote to stderr. The default
/// install is the encrypted one, so the replacement provides the default estate's
/// install key before it writes the Encrypted manifest.
pub(super) fn replace_stale_declaration(scratch: &Scratch) -> String {
    let (_, stderr) = install_until(
        scratch,
        &["install", "--target", "claude-code", "--yes"],
        STALE_REPLACED_PREFIX,
    );
    stderr
}
