// codechi:test zit
//! BUG-7 frozen catalog-open gate (S-11): under `MOOTX01_FROZEN=1` the binary
//! opens the estate catalog read-only (`EstateCatalog::open_frozen` /
//! `open_frozen_selecting`) and refuses a frozen SQLite record whose estate
//! path is not a regular file of at least one byte before the encryption
//! posture is resolved, so a frozen run writes no catalog file, no `databases/`
//! directory, no `db.key` and no `$HOME/.mootx01-key-backup`.
//!
//! Each test runs the built `aria-mcp` as a child with HOME and XDG_DATA_HOME
//! pointed at a fresh scratch directory, so the configuration directory is
//! `<scratch>/mootx01` and the key backup would land at
//! `<scratch>/.mootx01-key-backup`.

use genius_locus_kit::{EstateBackend, EstateCatalog, EstateRecordKind};
use std::path::{Path, PathBuf};
use crate::support::{run_aria_mcp, snapshot, tree, Mootx01Env, Scratch, FROZEN, LIVE};

/// AriaMcpKit `estate_registry::FROZEN_SQLITE_FIRST_RUN_REFUSED`.
const FROZEN_FIRST_RUN_REFUSED: &str = "frozen SQLite open requires an existing estate";
/// `$HOME/.mootx01-key-backup`, the install key backup a registered first run writes.
const KEY_BACKUP: &str = ".mootx01-key-backup";

/// Every path under `root` whose file name is `name`.
fn named(root: &Path, name: &str) -> Vec<PathBuf> {
    tree(root)
        .into_iter()
        .filter(|path| path.file_name().is_some_and(|n| n == name))
        .collect()
}

/// Pins BUG-7 (S-11): a frozen run with no catalog and no `--db` refuses the
/// absent default SQLite estate with the bare `FROZEN_SQLITE_FIRST_RUN_REFUSED`
/// line and exit 1, having written nothing at all: no catalog file, no
/// `databases/`, no `db.key`, no `.mootx01-key-backup`.
#[test]
fn frozen_with_no_catalog_refuses_and_leaves_nothing() {
    let scratch = Scratch::new();
    let output = run_aria_mcp(&scratch, &[], Mootx01Env::Inherited, FROZEN);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.contains(FROZEN_FIRST_RUN_REFUSED), "stderr: {stderr}");
    let written = tree(&scratch.0);
    assert!(written.is_empty(), "frozen run wrote to scratch: {written:?}");
}

/// Pins BUG-7 (S-11): a frozen run with `--db <path>/x` naming an existing
/// transient estate selects it through the read-only catalog open, serves it,
/// and exits 0 on stdin close without writing a catalog (`<scratch>/mootx01`)
/// or a key backup.
// slow: end-to-end product validation (live estate, FDC build): two aria-mcp startups, a live run that provisions the transient estate and the frozen run that serves it
#[test]
fn frozen_transient_db_selects_the_existing_estate() {
    let scratch = Scratch::new();
    let estate = scratch.0.join("est").join("x");
    let estate_argument = estate.to_str().expect("UTF-8 scratch path");

    let live = run_aria_mcp(&scratch, &["--db", estate_argument], Mootx01Env::Inherited, LIVE);
    let live_stderr = String::from_utf8_lossy(&live.stderr);
    assert_eq!(live.status.code(), Some(0), "premise: live provisioning run: {live_stderr}");
    let database = genius_locus_kit::EstateRecord::new("x", &estate).database_path();
    let provisioned = std::fs::metadata(&database).map(|m| m.len()).unwrap_or(0);
    assert!(provisioned > 0, "premise: live run provisioned {}: {:?}", database.display(), tree(&scratch.0));
    for entry in std::fs::read_dir(&scratch.0).expect("read scratch") {
        let path = entry.expect("scratch entry").path();
        if path.file_name().is_some_and(|n| n == "est") {
            continue;
        }
        if path.is_dir() {
            std::fs::remove_dir_all(&path).expect("remove scratch directory");
        } else {
            std::fs::remove_file(&path).expect("remove scratch file");
        }
    }

    let output = run_aria_mcp(&scratch, &["--db", estate_argument], Mootx01Env::Inherited, FROZEN);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(stderr.contains("aria-mcp: estate 'x' [Transient]"), "stderr: {stderr}");
    assert!(stderr.contains("stdin closed, exiting"), "stderr: {stderr}");
    assert!(!scratch.configuration().exists(), "frozen run wrote the catalog: {:?}", tree(&scratch.0));
    assert!(!scratch.0.join(KEY_BACKUP).exists(), "frozen run wrote {KEY_BACKUP}: {:?}", tree(&scratch.0));
}

#[test]
fn frozen_with_present_catalog_writes_nothing() {
    let scratch = Scratch::new();
    let configuration = scratch.configuration();
    std::fs::create_dir_all(&configuration).expect("create configuration directory");
    EstateCatalog::set_configuration_directory_override(Some(configuration.clone()));
    let created = EstateCatalog::create();
    EstateCatalog::set_configuration_directory_override(None);
    created.expect("create catalog");
    assert!(configuration.join("estatecatalog.json").is_file(), "premise: catalog exists");

    let estate = scratch.0.join("est").join("x");
    let estate_argument = estate.to_str().expect("UTF-8 scratch path");
    let live = run_aria_mcp(&scratch, &["--db", estate_argument], Mootx01Env::Inherited, LIVE);
    assert_eq!(live.status.code(), Some(0), "live provisioning: {}", String::from_utf8_lossy(&live.stderr));
    let manifest = estate.join("estate.json");
    assert!(manifest.is_file(), "premise: live provisioning wrote estate.json");
    std::fs::remove_file(manifest).expect("remove estate manifest");
    let before = snapshot(&scratch.0);

    let output = run_aria_mcp(&scratch, &["--db", estate_argument], Mootx01Env::Inherited, FROZEN);
    let after = snapshot(&scratch.0);
    let added: Vec<_> = after
        .iter()
        .filter(|(path, bytes)| {
            let empty_wal = path.to_string_lossy().ends_with("-wal") && bytes.as_deref() == Some(&[][..]);
            !before.contains_key(*path) && !empty_wal
        })
        .map(|(path, _)| path)
        .collect();
    let removed: Vec<_> = before.keys().filter(|path| !after.contains_key(*path)).collect();
    let changed: Vec<_> = before.keys().filter(|path| after.contains_key(*path) && before.get(*path) != after.get(*path)).collect();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(added.is_empty() && removed.is_empty() && changed.is_empty(),
        "frozen run changed scratch: added {added:?}, removed {removed:?}, changed {changed:?}; stderr: {stderr}");
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(stderr.contains("aria-mcp: estate 'x' [Transient]"), "stderr: {stderr}");
    assert!(stderr.contains("stdin closed, exiting"), "stderr: {stderr}");
}

/// Pins BUG-7 (S-11): an empty directory at the registered default estate's
/// database path is not an existing estate, although its length is not zero.
/// EstateEncryption's probe reads a directory as `Absent`, so with no manifest
/// declaring plaintext and no key beside it, a run that reached the posture
/// would mint a `db.key` and a `.mootx01-key-backup` for a new estate. The
/// frozen run refuses it with the bare `FROZEN_SQLITE_FIRST_RUN_REFUSED` line
/// and exit 1, and leaves the scratch tree and the catalog bytes as they were.
#[test]
fn frozen_with_directory_at_estate_path_refuses_and_writes_nothing() {
    let scratch = Scratch::new();
    let configuration = scratch.configuration();
    std::fs::create_dir_all(&configuration).expect("create configuration directory");
    EstateCatalog::set_configuration_directory_override(Some(configuration.clone()));
    let created = EstateCatalog::create();
    EstateCatalog::set_configuration_directory_override(None);
    let record = created.expect("GLK creates the catalog").active().clone();
    assert!(
        record.kind == EstateRecordKind::Registered && matches!(record.backend, EstateBackend::Sqlite),
        "premise: the active estate is a registered SQLite record"
    );
    let database = record.database_path();
    std::fs::create_dir_all(&database).expect("create a directory at the estate path");
    assert!(!record.manifest_path().exists(), "premise: no manifest declares the estate plaintext");
    assert!(named(&scratch.0, "db.key").is_empty(), "premise: no key: {:?}", tree(&scratch.0));
    assert!(!scratch.0.join(KEY_BACKUP).exists(), "premise: no {KEY_BACKUP}: {:?}", tree(&scratch.0));
    let catalog_path = configuration.join("estatecatalog.json");
    let catalog_before = std::fs::read(&catalog_path).expect("premise: catalog written");
    let before = tree(&scratch.0);

    let output = run_aria_mcp(&scratch, &[], Mootx01Env::Inherited, FROZEN);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let after = tree(&scratch.0);
    let added: Vec<&PathBuf> = after.iter().filter(|path| !before.contains(path)).collect();
    let removed: Vec<&PathBuf> = before.iter().filter(|path| !after.contains(path)).collect();
    assert!(
        added.is_empty() && removed.is_empty(),
        "frozen run changed the scratch tree: added {added:?}, removed {removed:?}; stderr: {stderr}"
    );
    let catalog_after = std::fs::read(&catalog_path).expect("catalog still present");
    assert!(catalog_before == catalog_after, "frozen run changed the catalog bytes");
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.lines().any(|line| line == FROZEN_FIRST_RUN_REFUSED), "stderr: {stderr}");
}
