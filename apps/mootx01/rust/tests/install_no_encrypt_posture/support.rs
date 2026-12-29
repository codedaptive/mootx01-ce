//! Setup shared by the install --no-encrypt gates: the scratch tree, the
//! bounded install run and the estate file names.

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use tempfile::TempDir;

/// The line the first install prints once it has recorded the plaintext choice.
pub(super) const DISABLED_PREFIX: &str = "Estate encryption: DISABLED";

/// How long one install run may take to print the line it is waited for.
const RUN_DEADLINE: Duration = Duration::from_secs(60);

/// The catalog's default estate name, which `install` reads as the active
/// estate. GeniusLocusKit names it `EstateCatalogNames::DEFAULT_ESTATE`.
const DEFAULT_ESTATE: &str = "default";

/// The estate's database and manifest files inside its directory.
pub(super) const ESTATE_DATABASE: &str = "estate.sqlite";
pub(super) const ESTATE_MANIFEST: &str = "estate.json";

/// A fresh scratch tree for one test: `home` is HOME, `data` is XDG_DATA_HOME.
pub(super) struct Scratch {
    _root: TempDir,
    home: PathBuf,
    pub(super) data: PathBuf,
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

    /// The configuration directory: `<XDG_DATA_HOME>/mootx01`.
    pub(super) fn config(&self) -> PathBuf {
        self.data.join("mootx01")
    }

    /// The default estate's directory, where `install` looks for the active
    /// estate: `<config>/databases/default`, as the catalog places it.
    pub(super) fn default_estate_dir(&self) -> PathBuf {
        self.config().join("databases").join(DEFAULT_ESTATE)
    }

    /// The command environment: HOME and XDG_DATA_HOME at the scratch tree, and
    /// no `MOOTX01_*` variable a developer's shell may export.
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
}

/// `run_install` with extra install flags, such as `--reuse-db`, appended to
/// `install --no-encrypt --target claude-code --yes`.
pub(super) fn run_install_with(scratch: &Scratch, extra: &[&str], until: &str) -> Vec<String> {
    let mut args = vec!["install", "--no-encrypt", "--target", "claude-code", "--yes"];
    args.extend_from_slice(extra);
    let mut child = scratch
        .command(&args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn mootx01 install");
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
    seen
}
