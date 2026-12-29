// codechi:test zit
// Kept whole under the small-files conversion: one behaviour's tests, under 300 lines.
//! `mootx01 reindex --lane keyword` on a historical estate: refuse, do not upgrade.
//!
//! Ruling: `mootx01 upgrade` is the only migration vehicle. The keyword reindex
//! opens its estate through `EstateRegistry::new_sqlite_for_maintenance_with_report_at`, whose
//! open runs the offline migration chain. A reindex must not be the command that
//! rewrites an estate's format, so when the estate is stamped below
//! `EstateFormatVersion::CURRENT` the reindex refuses,
//! exits 1, and leaves the estate as it was.
//!
//! Each spawn runs the real `mootx01` binary with HOME and XDG_DATA_HOME in a
//! scratch directory, the way `tests/tty_password.rs` isolates its spawns, so
//! the catalog the binary creates is the scratch one and never the developer's.
//!
//! Test 1 pins the refusal on a historical (1.16) estate. Test 2 is a regression
//! guard on a current estate: it must still reindex, so a fix that refuses every
//! estate fails here.

extern crate sqlcipher;

#[path = "../support/serial.rs"]
mod serial;

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Arc;

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit::EstateCatalogNames;
use genius_locus_kit_migrations::MigrationChainError;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use uuid::Uuid;

/// The owner the maintenance open records. `commands/reindex/run.rs` passes the same
/// value (`OWNER`). The reindex writes no memories, so the owner is provenance only.
const OWNER: &str = "aria-mcp-default";

/// The exit code a refused reindex must return. The binary returns it as
/// `exit::FAILURE`, which is 1.
const EXIT_FAILURE: i32 = 1;

/// The prefix `commands/reindex/run.rs` and `commands/reindex/refuse_historical.rs` write before the engine error it received.
const REFUSAL_PREFIX: &str = "mootx01 reindex: keyword reindex failed: ";

const REFUSAL_LINE: &str = "mootx01 reindex: keyword reindex failed: estate format 1.16 requires migration to 1.19; run mootx01 upgrade with the estate stopped";

const BELOW_FLOOR_LINE: &str = "mootx01 reindex: keyword reindex failed: estate format 0.9 is below this build's compiled migration floor 1.0";

/// The prefix of the stdout line a successful keyword reindex prints. The count
/// and the "left as they are" tail follow it and are not compared.
const REBUILT_PREFIX: &str = "mootx01 reindex: keyword index rebuilt for";

/// The `updated_at` written with the fixture stamp. The reindex never reads it,
/// so any fixed value keeps the fixture deterministic.
const STAMP_MILLIS: i64 = 1_790_300_000_000;

/// One test's scratch area: a HOME, an XDG_DATA_HOME, and the estate directory
/// the test passes to `--db`. All of it is removed when the value drops.
struct Scratch {
    _root: TempDir,
    home: PathBuf,
    data: PathBuf,
    /// `<root>/estates/<name>`. `--db` takes `<dir>/<name>`, so the directory's
    /// last component is the estate name. The name is a fixed word, not the
    /// random TempDir name: `EstateSelector` takes the last component as the name,
    /// and the TempDir name starts with a dot.
    estate: PathBuf,
}

impl Scratch {
    fn new(name: &str) -> Self {
        let root = TempDir::new().expect("create scratch directory");
        let home = root.path().join("home");
        let data = root.path().join("data");
        let estate = root.path().join("estates").join(name);
        std::fs::create_dir_all(&home).expect("create scratch HOME");
        std::fs::create_dir_all(&data).expect("create scratch XDG_DATA_HOME");
        std::fs::create_dir_all(&estate).expect("create estate directory");
        Scratch { _root: root, home, data, estate }
    }
}

/// The main database file of an estate directory: `<dir>/estate.sqlite`. This is
/// the file the reindex opens (`record.database_path()`), so it is the file whose
/// bytes must not change.
fn estate_database(estate: &Path) -> PathBuf {
    estate.join(EstateCatalogNames::DATABASE)
}

/// Create a current-format estate at `<estate>/estate.sqlite` through the same
/// maintenance open `mootx01 upgrade` uses. That open creates the full schema
/// and wires the corpus, and seeds no content.
fn create_current_estate(estate: &Path) {
    let _configuration_guard = crate::serial::lock_configuration();
    let path = estate_database(estate);
    let registry = EstateRegistry::new_sqlite_for_maintenance_with_report_at(
        &path.display().to_string(), OWNER, 1_700_000_000_123,
    )
        .expect("maintenance open creates a current estate").0;
    // The registry holds the file's connections. Dropping it closes them, so the
    // WAL is checkpointed into the main file before any later step reads it.
    drop(registry);
}

/// A raw storage handle on the estate file, opened the way the upgrade's other
/// steps open a maintenance-created estate.
fn raw_storage(estate: &Path) -> Arc<dyn Storage> {
    Arc::new(
        SqliteStorage::new(EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: estate_database(estate).display().to_string(),
                busy_timeout_secs: 5.0,
            },
        ))
        .expect("raw storage opens the estate file"),
    )
}

/// Rewrite the estate-format stamp to `version`. This is how the fixture becomes
/// a historical estate: the schema stays current, and only the stamp reads old.
/// The handle is dropped on return, so the file is closed before the caller runs
/// the reindex.
fn stamp(estate: &Path, version: EstateFormatVersion) {
    let storage = raw_storage(estate);
    EstateFormatStore::new(Arc::clone(&storage))
        .stamp(version, STAMP_MILLIS)
        .expect("stamp the estate format");
}

/// The estate-format stamp the estate carries, read through a raw handle that is
/// closed before the function returns.
fn read_stamp(estate: &Path) -> Option<EstateFormatVersion> {
    let storage = raw_storage(estate);
    EstateFormatStore::new(storage)
        .read_if_present()
        .expect("read the estate-format stamp")
}

/// The length and SHA-256 of the main database file. The WAL and SHM sidecars are
/// left out on purpose: SQLite creates and removes them around every open, so their
/// presence says nothing about the estate. The main file's bytes are the estate.
fn database_fingerprint(estate: &Path) -> (usize, String) {
    let path = estate_database(estate);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let digest = Sha256::digest(&bytes);
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    (bytes.len(), hex)
}

/// Run `mootx01 reindex --lane keyword --db <estate>` in the scratch environment.
/// stdin is null because the reindex reads nothing from it.
fn run_reindex(scratch: &Scratch) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mootx01"));
    cmd.args(["reindex", "--lane", "keyword", "--db"])
        .arg(&scratch.estate)
        .env("HOME", &scratch.home)
        .env("XDG_DATA_HOME", &scratch.data)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // A developer's shell may export MOOTX01_* variables that select a catalog,
    // a sidecar, or a resident port (MOOTX01_HTTP_PORT among them). Scrubbing
    // them all keeps the run on the scratch estate and nothing else.
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MOOTX01_") {
            cmd.env_remove(key);
        }
    }
    cmd.output().expect("run mootx01 reindex")
}

/// On a historical (1.16) estate the keyword reindex refuses. It exits 1 and
/// prints the refusal line, the estate's main database file is byte-identical
/// afterwards, and the stamp still reads 1.16.
#[test]
fn historical_estate_refuses_keyword_reindex_and_is_not_upgraded() {
    assert_eq!(
        REFUSAL_LINE,
        format!(
            "{REFUSAL_PREFIX}{}",
            MigrationChainError::MigrationRequired {
                cause: MigrationRequiredCause::FormatStamp {
                    stored: EstateFormatVersion::V1_16,
                    required: EstateFormatVersion::CURRENT,
                },
            }
        ),
        "the refusal literal must be the reindex prefix plus MigrationRequired's FormatStamp Display"
    );

    assert_reindex_refuses("historical", EstateFormatVersion::V1_16, REFUSAL_LINE);
}

#[test]
fn estate_below_the_compiled_floor_refuses_keyword_reindex_with_the_floor_line() {
    assert_reindex_refuses("below-floor", EstateFormatVersion { major: 0, minor: 9 }, BELOW_FLOOR_LINE);
}

fn assert_reindex_refuses(name: &str, version: EstateFormatVersion, refusal_line: &str) {
    let scratch = Scratch::new(name);
    create_current_estate(&scratch.estate);
    stamp(&scratch.estate, version);
    // Fixture check, run before the baseline fingerprint so that any side effect
    // of reading the stamp is part of the baseline. Without it a refusal could
    // pass on an estate that was never historical.
    assert_eq!(
        read_stamp(&scratch.estate),
        Some(version),
        "fixture: the estate must be stamped {version} before the reindex runs"
    );
    let before = database_fingerprint(&scratch.estate);

    let out = run_reindex(&scratch);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();

    // The exit code is the contract: a refusal is a failure, so a script that
    // runs `mootx01 reindex` sees a non-zero status.
    assert_eq!(
        out.status.code(),
        Some(EXIT_FAILURE),
        "reindex on a historical estate must exit {EXIT_FAILURE}; status {:?}\nstdout: {stdout:?}\nstderr: {stderr:?}",
        out.status
    );
    // The line is matched whole, not as a substring. A substring match would
    // accept a longer line that merely contains the refusal text.
    assert!(
        stderr.lines().any(|line| line == refusal_line),
        "stderr must carry the refusal line exactly; stderr was: {stderr:?}"
    );
    // The reindex must not have upgraded the estate. Equal bytes prove that
    // nothing was written: a migration rewrites the main file, a refusal does not.
    assert_eq!(
        database_fingerprint(&scratch.estate),
        before,
        "a refused reindex must leave {} byte-identical",
        estate_database(&scratch.estate).display()
    );
    // The stamp is the observable format. A reindex that upgraded the estate would
    // have stamped the current format here, which is why this reads the stamp again
    // after the run.
    assert_eq!(
        read_stamp(&scratch.estate),
        Some(version),
        "a refused reindex must leave the historical stamp in place"
    );
}

/// Regression guard: a current-format estate still reindexes. It exits 0 and
/// prints the rebuilt line on stdout. A fix that refuses every estate fails here.
#[test]
fn current_estate_still_reindexes_through_the_binary() {
    let scratch = Scratch::new("current");
    create_current_estate(&scratch.estate);

    let out = run_reindex(&scratch);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();

    assert!(
        out.status.success(),
        "reindex on a current estate must exit 0; status {:?}\nstdout: {stdout:?}\nstderr: {stderr:?}",
        out.status
    );
    // The resident quiesce prints its own stdout line (`  resident check: ...`)
    // before the rebuild line, so the rebuild
    // line is matched as one line of stdout, not as the whole of it.
    assert!(
        stdout.lines().any(|line| line.starts_with(REBUILT_PREFIX)),
        "stdout must carry the rebuilt line; stdout was: {stdout:?}\nstderr: {stderr:?}"
    );
}
