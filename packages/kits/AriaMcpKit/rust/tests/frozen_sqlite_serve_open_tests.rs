// codechi:test rit
//! A frozen SQLite serve open never writes to the estate (Spec §7.3).
//!
//! Drives the production entry point `ServerConfig::for_estate` with a
//! `RuntimeEstate::Sqlite`, the shape both Rust hosts pass:
//!   1. Frozen, the record's directory does not exist: the open is refused
//!      with `FROZEN_SQLITE_FIRST_RUN_REFUSED` and the directory is still
//!      absent (the serve open creates no directory under the frozen posture).
//!   2. An existing estate, created by a live open, whose `estate.json` is
//!      then deleted: a frozen open admits it and leaves the manifest absent.
//!
//! The posture, HOME and XDG directories are process-global. The test runs
//! its body in a fresh child before changing them, keeping unrelated opens
//! isolated from those settings. The child's directories point at scratch
//! storage so the opens never read or write the operator's install.

use aria_mcp::estate_posture::EstatePosture;
use aria_mcp::estate_registry::{EstateOpening, FROZEN_SQLITE_FIRST_RUN_REFUSED};
use aria_mcp::server::{RuntimeEstate, ServerConfig};
use genius_locus_kit::EstateRecord;

use crate::scratch;
use scratch::ScratchDir;

/// A SQLite runtime estate for `record`, opened transient (no federation, no
/// charters) with the plaintext encryption config, so no key store is involved.
fn sqlite_estate(record: &EstateRecord) -> RuntimeEstate {
    RuntimeEstate::Sqlite {
        record: record.clone(),
        opening: EstateOpening::TRANSIENT,
        encryption_config: persistence_kit::EstateEncryptionConfig::plaintext(),
    }
}

#[test]
fn frozen_sqlite_serve_open_creates_no_directory_and_leaves_the_manifest_as_found() {
    // MOOTX01_FROZEN, HOME and XDG directories are read by other registry opens and inherited by children.
    if crate::reexec::run_in_child() {
        return;
    }

    let scratch = ScratchDir::new("aria-frozen-sqlite-serve");
    std::env::set_var("HOME", scratch.path());
    std::env::set_var("XDG_DATA_HOME", scratch.join("data"));
    std::env::set_var("XDG_CONFIG_HOME", scratch.join("config"));
    std::env::set_var("XDG_CACHE_HOME", scratch.join("cache"));

    // 1. Frozen open of a record whose directory does not exist.
    std::env::set_var(EstatePosture::ENVIRONMENT_KEY, "1");
    assert!(EstatePosture::from_process_environment().is_frozen());
    let missing = EstateRecord::new("missing", scratch.join("estates").join("missing"));
    assert!(!missing.directory.exists(), "precondition: the estate directory is absent");
    let err = match ServerConfig::for_estate(sqlite_estate(&missing)) {
        Ok(_) => panic!("a frozen open of a missing SQLite estate must be refused"),
        Err(e) => e,
    };
    assert!(
        err.contains(FROZEN_SQLITE_FIRST_RUN_REFUSED),
        "the refusal must carry FROZEN_SQLITE_FIRST_RUN_REFUSED, got {err:?}"
    );
    assert!(
        !missing.directory.exists(),
        "a refused frozen open must leave no estate directory behind: {} exists",
        missing.directory.display()
    );

    // 2. An existing estate whose manifest is missing.
    std::env::remove_var(EstatePosture::ENVIRONMENT_KEY);
    assert!(!EstatePosture::from_process_environment().is_frozen());
    let existing = EstateRecord::new("existing", scratch.join("estates").join("existing"));
    let live = ServerConfig::for_estate(sqlite_estate(&existing)).expect("a live open creates the estate");
    drop(live);
    assert!(existing.database_path().exists(), "the live open created the database");
    assert!(existing.manifest_path().exists(), "the live open wrote the manifest");
    std::fs::remove_file(existing.manifest_path()).expect("remove the manifest");

    std::env::set_var(EstatePosture::ENVIRONMENT_KEY, "1");
    assert!(EstatePosture::from_process_environment().is_frozen());
    let frozen = ServerConfig::for_estate(sqlite_estate(&existing))
        .expect("a frozen open of an existing SQLite estate is admitted");
    drop(frozen);
    assert!(
        !existing.manifest_path().exists(),
        "a frozen open must leave the manifest as found (absent), but {} was written",
        existing.manifest_path().display()
    );

    std::env::remove_var(EstatePosture::ENVIRONMENT_KEY);
}
