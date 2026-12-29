//! The scratch HOME and XDG_DATA_HOME tree each test runs in.

use std::path::PathBuf;

use tempfile::TempDir;

// MARK: - Scratch tree

/// A fresh scratch tree for one test. `home` is HOME and `data` is XDG_DATA_HOME.
/// Both sit under `root`.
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

    /// The configuration directory: `<XDG_DATA_HOME>/mootx01` (MootProductIdentity).
    pub(super) fn config(&self) -> PathBuf {
        self.data.join("mootx01")
    }

    /// `<config>/estatecatalog.json`, the install catalog.
    pub(super) fn catalog_file(&self) -> PathBuf {
        self.config().join("estatecatalog.json")
    }

    /// `<config>/databases`, the default location for a bare estate name.
    pub(super) fn databases(&self) -> PathBuf {
        self.config().join("databases")
    }

    /// The directory a registered estate `name` lives in by default.
    pub(super) fn estate_dir(&self, name: &str) -> PathBuf {
        self.databases().join(name)
    }

    /// `<config>/daemon.port`, written by a resident before it serves.
    pub(super) fn daemon_port_file(&self) -> PathBuf {
        self.config().join("daemon.port")
    }
}
