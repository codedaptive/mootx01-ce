// codechi:test rit
//! commands/drain/tests.rs — tests of the drain finisher.

use std::path::Path;
use std::process::ExitCode;
use std::sync::Mutex;

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use persistence_kit::EstateEncryptionConfig;

use super::close_estates::close_estates;
use super::manifest_refresh_line::manifest_refresh_line;
use super::owner::OWNER;
use super::refresh_manifest::refresh_manifest;
use super::{run_with, wal_sidecars};
use crate::exit;
use crate::test_support::ConfigurationOverrideReset;

/// `mootx01 drain` ends with the estate closed: when it writes its last
/// line ("duties settled for …"), which the benchmark harness takes as
/// the signal to stop the process, no `*-wal` / `*-shm` sidecar is left
/// in the estate directory. A stash refuses a directory that still
/// carries one.
#[test]
fn drain_leaves_no_write_ahead_log_behind() {
    use genius_locus_kit::EstateCatalog;
    let _guard = crate::core::estate_adoption::CONFIGURATION_TEST_LOCK
        .lock().unwrap_or_else(|p| p.into_inner());
    let root = tempfile::tempdir().unwrap();
    EstateCatalog::set_configuration_directory_override(Some(root.path().join("config")));
    let _reset = ConfigurationOverrideReset;

    // A transient estate, provisioned by its first open and closed clean.
    let selector = root.path().join("estates/drain-wal").to_string_lossy().into_owned();
    let record = crate::core::estate_open::catalog(Some(&selector)).unwrap().active().clone();
    std::fs::create_dir_all(&record.directory).unwrap();
    {
        let path = record.database_path().to_string_lossy().into_owned();
        let reg = EstateRegistry::new_sqlite_with(
            &path, OWNER, EstateOpening::for_record(&record), EstateEncryptionConfig::plaintext())
            .expect("provision the fixture estate");
        close_estates(&reg, &record.directory);
    }
    assert!(record.database_path().is_file());
    assert!(wal_sidecars(&record.directory).is_empty(), "the fixture itself closed clean");

    // Observed at the instant the last line is written, which is when the
    // harness stops the process.
    let at_settled: Mutex<Option<Vec<String>>> = Mutex::new(None);
    let observe = |dir: &Path| {
        *at_settled.lock().unwrap() = Some(wal_sidecars(dir));
    };
    assert_eq!(run_with(Some(selector), Some(&observe), None), ExitCode::from(exit::OK));
    let left = at_settled.lock().unwrap().take().expect("the settled line was never written");
    assert!(
        left.is_empty(),
        "drain announced settlement with write-ahead-log sidecars still present: {left:?}"
    );
}

#[test]
fn manifest_refresh_line_prints_refreshed_fatal_or_nothing() {
    use genius_locus_kit_migrations::ManifestRefreshOutcome::{AlreadyMatched, Pending, Written};
    let cases = [
        ("written", Ok(Written), Some("mootx01 drain: estate manifest refreshed (format 1.19, schema 60)")),
        ("alreadyMatched", Ok(AlreadyMatched), None),
        ("pending", Ok(Pending), None),
        ("error", Err("probe"), Some("mootx01 drain fatal: estate migration/wiring failed: probe")),
    ];
    let mut failures = Vec::new();
    for (name, outcome, expected) in cases {
        let actual = manifest_refresh_line(&outcome);
        if actual.as_deref() != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn refresh_manifest_writes_without_admission_and_honours_the_declaration() {
    use genius_locus_kit::{EstateCatalog, EstateManifestEncryption, EstateRecord};
    let reg = EstateRegistry::new_inmemory_bare();
    let mut failures = Vec::new();
    for (name, declaration, expected) in [
        ("absent manifest, undeclared", None, EstateManifestEncryption::Plaintext),
        ("declared off", Some(EstateManifestEncryption::Off), EstateManifestEncryption::Off),
    ] {
        let root = tempfile::tempdir().unwrap();
        let record = EstateRecord::new("work", root.path().join("work"));
        let outcome = refresh_manifest(
            &reg, &record, EstateManifestEncryption::Plaintext, declaration, 1_700_000_000_000);
        let written = EstateCatalog::read_manifest(&record).map(|manifest| manifest.encryption);
        if !outcome || written != Ok(expected) {
            failures.push(format!("{name}: expected {expected:?}, got {outcome:?} and {written:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
