// codechi:test zut
//! Entry-point gates for an unset HOME (K-9). The shipped binary runs with HOME
//! removed and must do three things: provision a plaintext estate (a), provision
//! a deleted plaintext estate again through a preference command (b), and refuse
//! an encrypted estate with the reason, making no estate directory for it (c).
//!
//! The install-key backup location is `$HOME/.mootx01-key-backup`, and
//! `InstallKeyBackup::platform_default()` refuses loudly when HOME is unset. Only
//! an encrypted estate provides a key, so only an encrypted estate may ask for
//! that location. The unit gates in `commands/db/tests/` and `commands/preference/tests/`
//! hand their helpers a resolver that fails by hand, so they cannot see whether
//! the Create arm of `run()` or `estate_path` resolves the location early. These
//! tests spawn the binary, which does reach those entry points.

#![cfg(unix)]

use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

/// The cause an encrypted estate is refused with when HOME is unset.
const HOME_UNSET: &str = "HOME is not set";

/// The estate database file inside an estate directory.
const ESTATE_DATABASE: &str = "estate.sqlite";

/// A fresh XDG_DATA_HOME for one test. HOME is never created: the child runs
/// with HOME removed, so nothing it writes may land under a home directory.
struct Scratch {
    _root: TempDir,
    data: PathBuf,
}

impl Scratch {
    fn new() -> Self {
        let root = TempDir::new().expect("create scratch directory");
        let data = root.path().join("data");
        std::fs::create_dir_all(&data).expect("create scratch XDG_DATA_HOME");
        Scratch { _root: root, data }
    }

    /// The configuration directory the binary uses: `$XDG_DATA_HOME/mootx01`.
    fn config_dir(&self) -> PathBuf {
        self.data.join("mootx01")
    }

    /// Where `db create <name>` puts a registered estate: `<config>/databases/<name>`.
    fn estate_dir(&self, name: &str) -> PathBuf {
        self.config_dir().join("databases").join(name)
    }
}

/// Run `mootx01 <args>` with HOME removed and XDG_DATA_HOME at the scratch
/// directory. stdin is closed, so no command can take a password from it.
fn run_without_home(scratch: &Scratch, args: &[&str]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mootx01"));
    cmd.args(args)
        .env_remove("HOME")
        .env("XDG_DATA_HOME", &scratch.data)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // No MOOTX01_* variable selects the estate catalog, but a developer's shell
    // may set one for other reasons. Scrubbing them keeps the run hermetic: its
    // catalog is the scratch directory's and nothing else's.
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MOOTX01_") {
            cmd.env_remove(key);
        }
    }
    cmd.output().expect("spawn mootx01")
}

fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// (a) A plaintext create never asks for the backup location, so an unset HOME
/// does not stop it. The estate database is made.
#[test]
fn plaintext_create_succeeds_with_home_unset() {
    let s = Scratch::new();
    let out = run_without_home(&s, &["db", "create", "work", "--no-encrypt", "--no-sensitive-tiers"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "db create --no-encrypt must succeed with HOME unset:\n{}",
        stderr_of(&out)
    );
    assert!(s.estate_dir("work").join(ESTATE_DATABASE).is_file(), "the estate database is made");
}

/// (b) A registered plaintext estate whose database file is gone is provisioned
/// again by a preference command, with no backup location. Its manifest says
/// plaintext, so `estate_path` must not resolve one.
#[test]
fn preference_list_reprovisions_a_deleted_plaintext_estate_with_home_unset() {
    let s = Scratch::new();
    let created = run_without_home(&s, &["db", "create", "work", "--no-encrypt", "--no-sensitive-tiers"]);
    assert_eq!(created.status.code(), Some(0), "setup: db create must succeed:\n{}", stderr_of(&created));

    let dir = s.estate_dir("work");
    std::fs::remove_file(dir.join(ESTATE_DATABASE)).expect("setup: remove estate.sqlite");
    // A write-ahead log or shared-memory file beside a deleted database belongs
    // to that database, so it is removed with it when present.
    for sidecar in ["estate.sqlite-wal", "estate.sqlite-shm"] {
        let _ = std::fs::remove_file(dir.join(sidecar));
    }

    let out = run_without_home(&s, &["preference", "list", "--db", "work"]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "preference list must provision the deleted plaintext estate with HOME unset:\n{}",
        stderr_of(&out)
    );
    assert!(dir.join(ESTATE_DATABASE).is_file(), "the missing database is provisioned again");
}

/// (c) An encrypted create needs the backup location to provide its key, so an
/// unset HOME refuses it and the refusal names the cause. No estate directory is
/// made for the name.
#[test]
fn encrypted_create_refuses_with_home_unset_and_makes_no_estate_directory() {
    let s = Scratch::new();
    let out = run_without_home(&s, &["db", "create", "name2", "--no-sensitive-tiers"]);
    let err = stderr_of(&out);
    assert!(!out.status.success(), "an encrypted create must refuse with HOME unset:\n{err}");
    assert!(err.contains(HOME_UNSET), "the refusal names the cause:\n{err}");
    assert!(!s.estate_dir("name2").exists(), "no estate directory is made for name2");
}
