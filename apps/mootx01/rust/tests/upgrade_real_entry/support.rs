//! Setup shared by the real-entry gates: the scratch tree, the binary run and
//! the plaintext estate it registers.

use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use tempfile::TempDir;

/// The registered estate every test creates.
pub(super) const ESTATE: &str = "work";

/// The estate's database file inside its directory.
const ESTATE_DATABASE: &str = "estate.sqlite";

/// A fresh scratch tree: `home` is HOME, `data` is XDG_DATA_HOME.
pub(super) struct Scratch {
    _root: TempDir,
    home: PathBuf,
    data: PathBuf,
}

impl Scratch {
    pub(super) fn new() -> Self {
        let tree = TempDir::new().expect("create scratch directory");
        let home = tree.path().join("home");
        let data = tree.path().join("data");
        std::fs::create_dir_all(&home).expect("create scratch HOME");
        std::fs::create_dir_all(&data).expect("create scratch XDG_DATA_HOME");
        Scratch { _root: tree, home, data }
    }

    /// Where `db create work` puts the estate's database.
    pub(super) fn database(&self) -> PathBuf {
        self.data.join("mootx01").join("databases").join(ESTATE).join(ESTATE_DATABASE)
    }
}

/// Runs `mootx01 <args>` with HOME and XDG_DATA_HOME at the scratch tree, stdin
/// closed and every `MOOTX01_*` variable of the developer's shell removed.
pub(super) fn run(scratch: &Scratch, args: &[&str]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mootx01"));
    cmd.args(args)
        .env("HOME", &scratch.home)
        .env("XDG_DATA_HOME", &scratch.data)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MOOTX01_") {
            cmd.env_remove(key);
        }
    }
    cmd.output().expect("spawn mootx01")
}

/// Both streams and the status, for a failure message.
pub(super) fn describe(out: &Output) -> String {
    format!("{}\n--- stdout ---\n{}\n--- stderr ---\n{}", out.status,
        String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

/// Registers a plaintext estate through the binary, so the test process opens
/// its database without a key.
pub(super) fn create_plaintext_estate(scratch: &Scratch) {
    let out = run(scratch, &["db", "create", ESTATE, "--no-encrypt", "--no-sensitive-tiers"]);
    assert_eq!(out.status.code(), Some(0), "setup: db create --no-encrypt must succeed:\n{}", describe(&out));
}

pub(super) fn sqlite(scratch: &Scratch) -> persistence_kit::sqlite::SqliteStorage {
    persistence_kit::sqlite::SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: scratch.database().display().to_string(), busy_timeout_secs: 5.0 },
    )).expect("open the plaintext estate")
}
