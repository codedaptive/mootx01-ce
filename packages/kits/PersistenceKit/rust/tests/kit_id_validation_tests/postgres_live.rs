// codechi:test zit
//! Kit-ID validation on PostgreSQL (live only; see the module header).

use super::*;

// ─────────────────────────────────────────────────────────────────
// PostgreSQL (live only; see the module header)
// ─────────────────────────────────────────────────────────────────

#[test]
fn postgres_kit_id_registration_rejects_invalid_without_mutation() {
    let Some(db) = TestDatabase::from_env("postgres_kit_id_registration_rejects_invalid_without_mutation")
    else {
        return;
    };
    registration_refused_on_empty(&pg_storage(&db));
}

// slow: 11 invalid IDs each compare two live snapshots of three kit versions, table presence and typed rows.
#[test]
fn postgres_kit_id_populated_registration_refusal_preserves_state() {
    let Some(db) =
        TestDatabase::from_env("postgres_kit_id_populated_registration_refusal_preserves_state")
    else {
        return;
    };
    registration_refused_on_populated(&pg_storage(&db));
}

// slow: 99 refused renames cover empty, absent-target and existing-target states, including 44 live state snapshots.
#[test]
fn postgres_kit_id_rename_rejects_invalid_without_mutation() {
    let Some(db) = TestDatabase::from_env("postgres_kit_id_rename_rejects_invalid_without_mutation")
    else {
        return;
    };
    let storage = pg_storage(&db);
    // Empty-state refusals leave no fixture behind, so the populated phase can reuse the estate and pool.
    rename_refused_on_empty(&storage);
    rename_refused_on_populated(&storage);
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_kit_id_printable_ascii_registration_and_rename() {
    let Some(db) = TestDatabase::from_env("postgres_kit_id_printable_ascii_registration_and_rename")
    else {
        return;
    };
    accepted_ids_register_and_rename(&pg_storage(&db));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_kit_id_sql_identifier_failure_precedes_invalid_id() {
    let Some(db) =
        TestDatabase::from_env("postgres_kit_id_sql_identifier_failure_precedes_invalid_id")
    else {
        return;
    };
    sql_walk_precedes_kit_id(&pg_storage(&db));
}
