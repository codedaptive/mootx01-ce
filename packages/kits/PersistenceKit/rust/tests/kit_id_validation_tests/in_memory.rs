// codechi:test zit
//! Kit-ID validation on InMemory.

use super::*;

// ─────────────────────────────────────────────────────────────────
// InMemory
// ─────────────────────────────────────────────────────────────────

#[test]
fn in_memory_kit_id_registration_rejects_invalid_without_mutation() {
    registration_refused_on_empty(&InMemoryStorage::with_estate(Uuid::new_v4()));
}

#[test]
fn in_memory_kit_id_populated_registration_refusal_preserves_state() {
    registration_refused_on_populated(&InMemoryStorage::with_estate(Uuid::new_v4()));
}

#[test]
fn in_memory_kit_id_rename_rejects_invalid_without_mutation() {
    rename_refused_on_empty(&InMemoryStorage::with_estate(Uuid::new_v4()));
    rename_refused_on_populated(&InMemoryStorage::with_estate(Uuid::new_v4()));
}

#[test]
fn in_memory_kit_id_printable_ascii_registration_and_rename() {
    accepted_ids_register_and_rename(&InMemoryStorage::with_estate(Uuid::new_v4()));
}

#[test]
fn in_memory_kit_id_sql_identifier_failure_precedes_invalid_id() {
    sql_walk_precedes_kit_id(&InMemoryStorage::with_estate(Uuid::new_v4()));
}
