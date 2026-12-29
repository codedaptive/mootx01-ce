//! The scratch tree each notice gate runs in, the finished `mootx01` run, and the
//! tree snapshot and file-mode helpers the gates share.

use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

/// The install-key file name beside a registered estate's database.
const KEY_FILE: &str = "db.key";

/// The estate's database file inside its directory.
pub(super) const ESTATE_DATABASE: &str = "estate.sqlite";

/// The estate every test registers.
pub(super) const ESTATE: &str = "work";

pub(super) const DEFAULT_ESTATE: &str = "default";

/// A fresh scratch tree for one test: `home` is HOME, `data` is XDG_DATA_HOME.
/// Both sit under `root`, so one snapshot of `root` sees everything a command
/// could write, the install-key backup location included.
pub(super) struct Scratch {
    _root: TempDir,
    pub(super) root: PathBuf,
    pub(super) home: PathBuf,
    pub(super) data: PathBuf,
}

impl Scratch {
    pub(super) fn new() -> Self {
        let tree = TempDir::new().expect("create scratch directory");
        let root = tree.path().to_path_buf();
        let home = root.join("home");
        let data = root.join("data");
        std::fs::create_dir_all(&home).expect("create scratch HOME");
        std::fs::create_dir_all(&data).expect("create scratch XDG_DATA_HOME");
        Scratch { _root: tree, root, home, data }
    }

    /// Where `db create <name>` puts a registered estate: `<config>/databases/<name>`.
    pub(super) fn estate_dir(&self) -> PathBuf {
        self.data.join("mootx01").join("databases").join(ESTATE)
    }

    /// The key path beside the estate's database.
    pub(super) fn key_path(&self) -> PathBuf {
        self.estate_dir().join(KEY_FILE)
    }

    /// Where `install` looks for the active estate: `<config>/databases/default`.
    pub(super) fn default_estate_dir(&self) -> PathBuf {
        self.data.join("mootx01").join("databases").join(DEFAULT_ESTATE)
    }

    /// The key path beside the default estate's database.
    pub(super) fn default_key_path(&self) -> PathBuf {
        self.default_estate_dir().join(KEY_FILE)
    }
}

/// Run `mootx01 <args>` with HOME and XDG_DATA_HOME at the scratch tree. stdin
/// is closed, so no command can take a password from it.
pub(super) fn run(scratch: &Scratch, args: &[&str]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mootx01"));
    cmd.args(args)
        .env("HOME", &scratch.home)
        .env("XDG_DATA_HOME", &scratch.data)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // A developer's shell may export MOOTX01_* for other reasons. Scrubbing them
    // keeps the run hermetic: its catalog is the scratch tree's and nothing else's.
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MOOTX01_") {
            cmd.env_remove(key);
        }
    }
    cmd.output().expect("spawn mootx01")
}

pub(super) fn stdout_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

pub(super) fn stderr_of(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// The install-key backup folder under the scratch HOME.
pub(super) fn backup_folder(scratch: &Scratch) -> PathBuf {
    scratch.home.join(".mootx01-key-backup")
}

/// How many backup records the scratch tree holds. The folder may be absent.
pub(super) fn backup_records(scratch: &Scratch) -> usize {
    std::fs::read_dir(backup_folder(scratch)).map(|entries| entries.count()).unwrap_or(0)
}

/// Every file and directory under `root`, keyed by path relative to it: a
/// directory maps to `None`, a file to its bytes.
pub(super) fn snapshot(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    fn walk(dir: &Path, root: &Path, out: &mut BTreeMap<PathBuf, Option<Vec<u8>>>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.expect("read directory entry").path();
            let relative = path.strip_prefix(root).expect("entry lies under the scratch root").to_path_buf();
            if path.is_dir() {
                out.insert(relative, None);
                walk(&path, root, out);
            } else {
                out.insert(relative, Some(std::fs::read(&path).expect("read scratch file")));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

/// Sets the permission bits of `path`.
pub(super) fn set_mode(path: &Path, mode: u32) {
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("setup: set the file mode");
}
