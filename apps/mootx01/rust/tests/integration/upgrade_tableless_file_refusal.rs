//! `mootx01 upgrade` refuses a non-empty SQLite file with no tables as not an
//! estate at its schema step, and writes no table, format stamp or ledger row
//! into it (S-513, S-518).
//!
//! The built binary runs against a registered plaintext estate under a scratch
//! HOME and XDG_DATA_HOME, whose database is replaced by a file that holds a
//! database header and no table. Only a zero-length file is a new database, so
//! this one is neither new nor an estate. The test does not compare bytes: the
//! step's raw SQLite open sets the WAL pragma, which is connection setup, not an
//! estate write (S-518). The Swift twin is
//! `Tests/Integration/Mootx01CLIIntegrationTests/UpgradeTablelessFileRefusalTests.swift`.
//!
//! Integration kind: real binary subprocesses over real SQLite files.

#![cfg(unix)]

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;

/// The registered estate the test creates.
const ESTATE: &str = "work";

/// The schema step's refusal for a non-empty file with no tables. Both ports
/// print these bytes.
const REFUSAL: &str = "refused: this database is not empty but holds no tables, so it is not a mootx01 estate; nothing was changed";

/// A fresh scratch tree: `home` is HOME, `data` is XDG_DATA_HOME.
struct Scratch {
    _root: TempDir,
    home: PathBuf,
    data: PathBuf,
}

impl Scratch {
    fn new() -> Self {
        let tree = TempDir::new().expect("create scratch directory");
        let home = tree.path().join("home");
        let data = tree.path().join("data");
        std::fs::create_dir_all(&home).expect("create scratch HOME");
        std::fs::create_dir_all(&data).expect("create scratch XDG_DATA_HOME");
        Scratch { _root: tree, home, data }
    }

    /// Where `db create work` puts the estate's database.
    fn database(&self) -> PathBuf {
        self.data.join("mootx01").join("databases").join(ESTATE).join("estate.sqlite")
    }
}

/// Runs `mootx01 <args>` with HOME and XDG_DATA_HOME at the scratch tree, stdin
/// closed and every `MOOTX01_*` variable of the developer's shell removed.
fn run(scratch: &Scratch, args: &[&str]) -> Output {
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
fn describe(out: &Output) -> String {
    format!("{}\n--- stdout ---\n{}\n--- stderr ---\n{}", out.status,
        String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

/// The names of every table in the file at `path`.
fn table_names(path: &Path) -> Vec<String> {
    let connection = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("SQLite initialization must succeed")
        .expect("open the database read-only");
    let mut statement = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
        .expect("prepare the table listing");
    let names = statement
        .query_map([], |row| row.get::<_, String>(0))
        .expect("list the tables")
        .collect::<Result<Vec<_>, _>>()
        .expect("read the table names");
    names
}

/// A non-empty SQLite file with no tables at the estate's database path is
/// refused at the `schema` step: stdout carries the step's refusal line, stderr
/// one typed failure with no rerun advice, no later step runs, and the file
/// still holds no table, so no `glk_estate_format` row and no
/// `_storagekit_migrations` (LocusKit ledger) row.
#[test]
fn schema_step_refuses_a_non_empty_file_with_no_tables() {
    let s = Scratch::new();
    let out = run(&s, &["db", "create", ESTATE, "--no-encrypt", "--no-sensitive-tiers"]);
    assert_eq!(out.status.code(), Some(0), "setup: db create --no-encrypt must succeed:\n{}", describe(&out));

    // Replace the created database with a header-only file: setting user_version
    // writes the database header and creates no table.
    let database = s.database();
    for suffix in ["", "-wal", "-shm"] {
        let path = PathBuf::from(format!("{}{suffix}", database.display()));
        if path.exists() {
            std::fs::remove_file(&path).expect("setup: remove the created database file");
        }
    }
    {
        let connection = persistence_kit::sqlite_open_v2(&database, rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed")
            .expect("setup: create the header-only file");
        connection.execute_batch("PRAGMA user_version = 7").expect("setup: write the database header");
    }
    assert!(std::fs::metadata(&database).expect("setup: stat the file").len() > 0, "setup: the file is not empty");
    assert!(table_names(&database).is_empty(), "setup: the file holds no table");

    let out = run(&s, &["upgrade", "--backfill-only", "--db", ESTATE]);
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_ne!(out.status.code(), Some(0), "a file that is not an estate fails the upgrade:\n{}", describe(&out));
    assert!(stdout.contains(&format!("  ✗ schema upgrade {REFUSAL}")), "stdout carries the schema line:\n{}", describe(&out));
    let typed: Vec<&str> = stderr.lines().filter(|line| line.starts_with("upgrade estate step ")).collect();
    assert_eq!(typed, [format!("upgrade estate step schema failed: {REFUSAL}")],
        "one typed failure, naming the schema step:\n{}", describe(&out));
    assert!(!stderr.contains("Run `mootx01 upgrade` to retry."), "no rerun advice for a file a rerun cannot clear:\n{}", describe(&out));
    assert!(!stdout.contains("matrix records prepared"), "no step after the schema step runs:\n{}", describe(&out));

    let tables = table_names(&database);
    assert!(tables.is_empty(), "a refused file is given no table: {tables:?}");
    assert!(!tables.iter().any(|t| t == "glk_estate_format"), "no format row: the format table is absent");
    assert!(!tables.iter().any(|t| t == "_storagekit_migrations"), "no LocusKit ledger row: the ledger table is absent");
}
