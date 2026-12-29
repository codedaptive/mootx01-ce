//! Running the binary for a command that exits on its own, and reading its output.

use std::path::Path;
use std::process::{Command, Output, Stdio};

use super::scratch_tree::Scratch;

// MARK: - Running the binary

/// The command a test runs: `mootx01 <args>` with HOME and XDG_DATA_HOME at the
/// scratch tree, every inherited MOOTX01_* variable removed, then `env` set. stdin
/// is closed, so no command can take a password from it.
pub(super) fn command(scratch: &Scratch, args: &[&str], env: &[(&str, &str)]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mootx01"));
    cmd.args(args)
        .env("HOME", &scratch.home)
        .env("XDG_DATA_HOME", &scratch.data)
        .stdin(Stdio::null());
    // A developer's shell may export MOOTX01_* for other reasons. Scrubbing them
    // keeps the run hermetic: a test sets exactly the variables it means.
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MOOTX01_") {
            cmd.env_remove(key);
        }
    }
    for (key, value) in env {
        cmd.env(key, value);
    }
    cmd
}

/// Run a command that exits on its own, capturing its output.
pub(super) fn run(scratch: &Scratch, args: &[&str]) -> Output {
    command(scratch, args, &[])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn mootx01")
}

pub(super) fn stdout_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

pub(super) fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

pub(super) fn read_text(path: &Path) -> String {
    String::from_utf8_lossy(&std::fs::read(path).unwrap_or_default()).into_owned()
}
