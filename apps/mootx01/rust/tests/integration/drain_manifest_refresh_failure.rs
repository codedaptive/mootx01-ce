//! `drain_manifest_refresh_failure`: a drain whose estate manifest refresh fails
//! exits 1 and never writes its settled line.
//!
//! Integration group: it provisions a real SQLite estate on disk through the real
//! catalog open. It runs `run_with` in-process so `std::process::id()` here is the
//! pid GLK's atomic manifest write puts in its temporary file name
//! (`.estate.json.<pid>.tmp`); a directory created at that path makes the
//! refresh fail. This binary holds one test, so the process-global
//! configuration-directory override needs no lock.

extern crate sqlcipher;

use std::path::Path;
use std::process::ExitCode;
use std::sync::Mutex;

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use genius_locus_kit::EstateCatalog;
use persistence_kit::EstateEncryptionConfig;
use mootx01_cli::commands::drain::run_with;
use mootx01_cli::core::estate_open::catalog;
use mootx01_cli::exit;
use mootx01_cli::test_support::ConfigurationOverrideReset;

#[test]
fn drain_exits_failure_when_the_manifest_refresh_fails() {
    let root = tempfile::tempdir().unwrap();
    EstateCatalog::set_configuration_directory_override(Some(root.path().join("config")));
    let _reset = ConfigurationOverrideReset;

    let selector = root.path().join("estates/drain-refresh").to_string_lossy().into_owned();
    let record = catalog(Some(&selector)).unwrap().active().clone();
    std::fs::create_dir_all(&record.directory).unwrap();
    {
        // The fixture estate, provisioned by its first open under drain's host
        // identity and closed through the coordinator as drain closes its own.
        let path = record.database_path().to_string_lossy().into_owned();
        let reg = EstateRegistry::new_sqlite_with(
            &path, "aria-mcp-default", EstateOpening::for_record(&record), EstateEncryptionConfig::plaintext())
            .expect("provision the fixture estate");
        let mut coord = reg.coord.lock().unwrap();
        for handle in coord.handles() {
            coord.close(&handle).expect("close the fixture estate");
        }
    }
    // The catalog and posture can read the estate, but the atomic manifest
    // write cannot create its temporary file over a directory.
    std::fs::create_dir(record.directory.join(format!(".estate.json.{}.tmp", std::process::id()))).unwrap();
    let settled = Mutex::new(false);
    let observe = |_: &Path| *settled.lock().unwrap() = true;
    assert_eq!(run_with(Some(selector), Some(&observe), None), ExitCode::from(exit::FAILURE));
    assert!(!*settled.lock().unwrap(), "drain announced settlement after the refresh failed");
}
