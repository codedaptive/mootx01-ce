// codechi:test rit
//! Refused non-estates and pre-ledger estates keep their main file and committed WAL frames.

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use aria_mcp::server::RuntimeEstate;
use genius_locus_kit::EstateRecord;
use rusqlite::OpenFlags;
use std::fs;
use std::path::Path;

use crate::scratch::ScratchDir;

#[test]
fn refused_non_estate_keeps_bytes() {
    // Catalog and product configuration readers share process-wide environment.
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("refused-non-estate");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(
        scratch.path().to_path_buf(),
    ));
    std::env::set_var("HOME", scratch.path());
    std::env::set_var("XDG_DATA_HOME", scratch.join("data"));
    std::env::set_var("XDG_CONFIG_HOME", scratch.join("config"));
    std::env::set_var("XDG_CACHE_HOME", scratch.join("cache"));

    let mut failures = 0;
    for (fixture, mode, header) in [("rollback", "DELETE", 1), ("wal", "WAL", 2), ("pre-ledger", "DELETE", 1), ("audit-table", "DELETE", 1)] {
        for entry in ["serve", "mount"] {
            let row = format!("{fixture}/{entry}");
            let record = EstateRecord::new(&row, scratch.join("estates").join(fixture).join(entry));
            fs::create_dir_all(&record.directory).expect("create fixture directory");
            let path = record.database_path().to_string_lossy().into_owned();
            let wal = format!("{path}-wal");
            let shm = format!("{path}-shm");
            if fixture == "pre-ledger" {
                fs::copy(
                    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../PersistenceKit/Tests/Conformance/historical_reserve12.flat.sqlite"),
                    &path,
                ).expect("copy pre-ledger fixture");
            } else {
                let conn = persistence_kit::sqlite_open_v2(
                    Path::new(&path),
                    OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
                )
                .expect("initialize SQLite")
                .expect("open fixture");
                conn.execute_batch(&format!(
                    "PRAGMA journal_mode={mode}; {}",
                    if fixture == "audit-table" {
                        "CREATE TABLE _storagekit_audit (id INTEGER PRIMARY KEY);"
                    } else {
                        "CREATE TABLE example (value TEXT); INSERT INTO example VALUES ('row');"
                    }
                ))
                .expect("create ordinary SQLite fixture");
                // Save committed frames before closing the last SQLite connection checkpoints them.
                let copies = if fixture == "wal" {
                    Some((fs::read(&path).expect("read main"), fs::read(&wal).expect("read WAL")))
                } else {
                    None
                };
                conn.close().expect("close fixture");
                if let Some((main, frames)) = copies {
                    fs::write(&path, main).expect("restore main");
                    fs::write(&wal, frames).expect("restore WAL");
                }
            }
            let main_before = fs::read(&path).expect("read fixture main");
            assert!(main_before.len() >= 20, "{row}: fixture has a header");
            assert_eq!(&main_before[18..20], &[header, header], "{row}: fixture journal header");
            let wal_before = match fs::read(&wal) {
                Ok(bytes) => Some(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => panic!("{row}: read fixture WAL: {error}"),
            };
            if fixture == "wal" {
                assert!(wal_before.as_ref().is_some_and(|bytes| !bytes.is_empty()), "{row}: WAL has committed frames");
            }

            let shm_before = Path::new(&shm).exists();
            let refusal = match entry {
                "serve" => EstateRegistry::new_sqlite(&path, "test-owner").err(),
                "mount" => EstateRegistry::new_inmemory_bare().open_mount(RuntimeEstate::Sqlite {
                    record,
                    opening: EstateOpening::TRANSIENT,
                    encryption_config: persistence_kit::EstateEncryptionConfig::plaintext(),
                }).err(),
                _ => unreachable!(),
            };
            let expected = if fixture == "pre-ledger" || fixture == "audit-table" {
                format!("aria-mcp: cannot open SQLite estate at {path:?}: the estate predates the PersistenceKit schema ledger; run mootx01 upgrade with the estate stopped")
            } else {
                format!("aria-mcp: cannot open SQLite estate at {path:?}: the database has no PersistenceKit schema ledger: it is not an estate, and aria-mcp never creates an estate over it")
            };
            let main_after = fs::read(&path).expect("read main after refusal");
            let wal_after = match fs::read(&wal) {
                Ok(bytes) => Some(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => panic!("{row}: read WAL after refusal: {error}"),
            };
            // Keep running every row and every assertion so the failure identifies each violation.
            failures += usize::from(std::panic::catch_unwind(|| {
                assert_eq!(refusal.as_deref(), Some(expected.as_str()), "{row}: refusal");
            }).is_err());
            failures += usize::from(std::panic::catch_unwind(|| {
                assert!(main_after == main_before, "{row}: main bytes changed");
            }).is_err());
            failures += usize::from(std::panic::catch_unwind(|| {
                assert!(wal_after == wal_before, "{row}: WAL presence or bytes changed");
            }).is_err());
            // A WAL-mode read may create -shm; a rollback-journal read does not.
            if fixture != "wal" {
                failures += usize::from(std::panic::catch_unwind(|| {
                    assert_eq!(Path::new(&shm).exists(), shm_before, "{row}: -shm presence changed");
                }).is_err());
            }
        }
    }
    assert_eq!(failures, 0, "row assertions failed");
}
