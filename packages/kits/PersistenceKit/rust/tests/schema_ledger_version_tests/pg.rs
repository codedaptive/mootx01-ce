// codechi:test zit
//! The ledger-version reads on PostgreSQL.

use crate::common::TestDatabase;
use persistence_kit::error::StorageError;
use persistence_kit::Storage;
use super::support::*;
use super::support_assertions::*;

// ─────────────────────────────────────────────────────────────────
// PostgreSQL. Live only when PERSISTENCEKIT_PG_URL names a scratch server.
// ─────────────────────────────────────────────────────────────────

/// G2: a new PostgreSQL database reads `Absent` and 0, and the reads create
/// no `_storagekit_meta`.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn pg_new_database_reads_absent() {
    let Some(db) = TestDatabase::from_env("pg_slv_g2") else { return };
    let storage = storage_at(&db);
    assert_never_opened_reads_absent(&storage);
}

/// G4 on PostgreSQL.
#[test]
fn pg_open_records_version_and_other_kit_reads_version_zero() {
    let Some(db) = TestDatabase::from_env("pg_slv_g4") else { return };
    let storage = storage_at(&db);
    assert_open_records_version_and_other_kit_reads_zero(&storage);
}

/// G5 on PostgreSQL.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn pg_open_at_version_zero_reads_version_zero() {
    let Some(db) = TestDatabase::from_env("pg_slv_g5") else { return };
    let storage = storage_at(&db);
    assert_open_at_version_zero_reads_version_zero(&storage);
}

/// G6 on PostgreSQL.
#[test]
fn pg_migrate_without_open_records_version() {
    let Some(db) = TestDatabase::from_env("pg_slv_g6") else { return };
    let storage = storage_at(&db);
    assert_migrate_without_open_records_version(&storage);
}

/// G7 on PostgreSQL.
#[test]
fn pg_refused_open_leaves_ledger_absent() {
    let Some(db) = TestDatabase::from_env("pg_slv_g7") else { return };
    let storage = storage_at(&db);
    assert_refused_open_leaves_ledger_absent(&storage);
}

/// G10 on PostgreSQL: a closed pool is `BackendUnavailable` on both reads.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn pg_closed_pool_is_backend_unavailable_on_both_reads() {
    let Some(db) = TestDatabase::from_env("pg_slv_g10") else { return };
    let storage = storage_at(&db);
    storage.open(&schema_with_t(1)).expect("kit k opens at version 1");
    storage.close().expect("close");
    let ledger = storage.schema_ledger_version_for(KIT);
    assert!(
        matches!(ledger, Err(StorageError::BackendUnavailable { .. })),
        "a closed pool must be BackendUnavailable: {ledger:?}"
    );
    let current = storage.current_schema_version_for(KIT);
    assert!(
        matches!(current, Err(StorageError::BackendUnavailable { .. })),
        "a closed pool must be BackendUnavailable: {current:?}"
    );
}
