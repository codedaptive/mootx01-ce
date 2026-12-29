// codechi:test zit
use super::*;


#[test]
fn sqlite_kit_id_registration_rejects_invalid_without_mutation() {
    registration_refused_on_empty(&*uncached_sqlite_storage!());
}

#[test]
fn sqlite_kit_id_populated_registration_refusal_preserves_state() {
    registration_refused_on_populated(&*uncached_sqlite_storage!());
}

#[test]
fn sqlite_kit_id_rename_rejects_invalid_without_mutation() {
    rename_refused_on_empty(&*uncached_sqlite_storage!());
    rename_refused_on_populated(&*uncached_sqlite_storage!());
}

#[test]
fn sqlite_kit_id_printable_ascii_registration_and_rename() {
    accepted_ids_register_and_rename(&*uncached_sqlite_storage!());
}

#[test]
fn sqlite_kit_id_sql_identifier_failure_precedes_invalid_id() {
    sql_walk_precedes_kit_id(&*uncached_sqlite_storage!());
}
