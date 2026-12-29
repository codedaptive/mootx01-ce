// codechi:test zit

#[cfg(feature = "test-support")]
use persistence_kit::error::StorageError;
use persistence_kit::schema::{Migration, SchemaDeclaration};
use persistence_kit::Storage;
use super::support::*;
use super::support_assertions::*;


#[test]
fn sqlite_table_exists_is_true_for_a_declared_present_table() {
    let storage = sqlite_scratch("tex_sqlite_present");
    assert_declared_table_is_present(&*storage);
}

#[test]
fn sqlite_table_exists_is_false_for_an_absent_name() {
    let storage = sqlite_scratch("tex_sqlite_absent");
    assert_absent_name_is_absent(&*storage);
}

#[test]
fn sqlite_table_exists_folds_ascii_case() {
    let storage = sqlite_scratch("tex_sqlite_case");
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    assert_eq!(storage.table_exists("T"), Ok(true), "SQLite folds ASCII case on lookup");
}

#[test]
fn sqlite_table_exists_refuses_an_invalid_identifier() {
    let storage = sqlite_scratch("tex_sqlite_invalid");
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    assert_invalid_identifiers_are_refused(&*storage);
}

#[test]
fn sqlite_table_exists_refuses_the_reserved_prefix_in_any_ascii_case() {
    let storage = sqlite_scratch("tex_sqlite_reserved");
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    assert_eq!(storage.table_exists("_storagekit_meta"), Err(reserved("_storagekit_meta")));
    assert_eq!(
        storage.table_exists("_STORAGEKIT_meta"),
        Err(reserved("_STORAGEKIT_meta")),
        "the reserved check is ASCII case-insensitive on SQLite"
    );
}

#[cfg(feature = "test-support")]
#[test]
fn sqlite_table_exists_returns_a_failed_catalog_read_as_an_error_not_false() {
    let storage = sqlite_scratch("tex_sqlite_catalog_fail");
    storage.open(&schema(1, vec![table("t")])).expect("kit declares t");
    storage.fail_next_catalog_read_for_test();
    let failed = storage.table_exists("t");
    assert!(
        matches!(failed, Err(StorageError::BackendError { .. })),
        "a failed catalog read must be BackendError, not Ok(false): {failed:?}"
    );
    assert_eq!(storage.table_exists("t"), Ok(true), "the seam fails one read; the next read answers");
}
