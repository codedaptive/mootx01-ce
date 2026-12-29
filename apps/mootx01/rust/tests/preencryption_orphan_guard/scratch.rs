//! The scratch tree each orphan-guard run gets, and the bounded runs of the
//! `mootx01` binary inside it that end on their own.

use std::fs::File;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use tempfile::TempDir;

use super::refusal::Run;

/// How long one run may take before it is stopped. A guard that refuses exits in
/// milliseconds, so this bounds only a run that proceeds and must be ended.
const RUN_DEADLINE: Duration = Duration::from_secs(30);

/// How often a running command is polled for exit.
pub(super) const POLL_INTERVAL: Duration = Duration::from_millis(50);

/// The key backup folder, under HOME, that holds one record per encrypted estate
/// key. On non-Windows the product places it at `$HOME/.mootx01-key-backup`.
const KEY_BACKUP_DIRECTORY: &str = ".mootx01-key-backup";

/// A fresh scratch tree for one test. `home` is HOME and `data` is XDG_DATA_HOME.
pub(super) struct Scratch {
    _tree: TempDir,
    /// The canonical root. Canonical, so the paths the binary prints match the paths
    /// the test builds. Without it a `/var` to `/private/var` symlink on macOS would
    /// make the recovery-path check spell the same file differently.
    pub(super) root: PathBuf,
    home: PathBuf,
    data: PathBuf,
}

impl Scratch {
    pub(super) fn new() -> Self {
        let tree = TempDir::new().expect("create scratch directory");
        let root = std::fs::canonicalize(tree.path()).expect("canonicalize scratch directory");
        let home = root.join("home");
        let data = root.join("data");
        std::fs::create_dir_all(&home).expect("create scratch HOME");
        std::fs::create_dir_all(&data).expect("create scratch XDG_DATA_HOME");
        Scratch { _tree: tree, root, home, data }
    }

    /// `<data>/mootx01/databases`: the catalog's default location. A bare estate name
    /// is created beneath it, and the default estate lives in it.
    pub(super) fn databases(&self) -> PathBuf {
        self.data.join("mootx01").join("databases")
    }

    /// The key backup folder under this scratch HOME.
    pub(super) fn key_backup(&self) -> PathBuf {
        self.home.join(KEY_BACKUP_DIRECTORY)
    }

    /// The command environment: HOME and XDG_DATA_HOME at the scratch tree, stdin at
    /// /dev/null, and no `MOOTX01_*` variable a developer's shell may export. A stdio
    /// `serve` reads stdin, so /dev/null lets it reach end of input and exit.
    pub(super) fn command(&self, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_mootx01"));
        cmd.args(args)
            .env("HOME", &self.home)
            .env("XDG_DATA_HOME", &self.data)
            .stdin(Stdio::null());
        for (key, _) in std::env::vars_os() {
            if key.to_string_lossy().starts_with("MOOTX01_") {
                cmd.env_remove(key);
            }
        }
        cmd
    }

    /// Runs `mootx01` with `args` to exit, or stops it at `RUN_DEADLINE`. Output goes
    /// to log files in the scratch root, not pipes, so a child that outlives a stopped
    /// run cannot hold the test open. `label` names the two log files.
    pub(super) fn run(&self, label: &str, args: &[&str]) -> Run {
        self.run_command(label, self.command(args))
    }

    /// Like `run`, with HOME removed from the child's environment. The refusal has to
    /// appear with HOME unset, so no step that needs HOME may run ahead of the guard.
    pub(super) fn run_home_unset(&self, label: &str, args: &[&str]) -> Run {
        let mut cmd = self.command(args);
        cmd.env_remove("HOME");
        self.run_command(label, cmd)
    }

    /// The body `run` and `run_home_unset` share: spawn `cmd` and wait for it.
    fn run_command(&self, label: &str, mut cmd: Command) -> Run {
        let stdout_path = self.root.join(format!("{label}.stdout"));
        let stderr_path = self.root.join(format!("{label}.stderr"));
        let mut child = cmd
            .stdout(Stdio::from(File::create(&stdout_path).expect("setup: create stdout log")))
            .stderr(Stdio::from(File::create(&stderr_path).expect("setup: create stderr log")))
            .spawn()
            .expect("spawn mootx01");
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
}
