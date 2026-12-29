// codechi:test zit

use persistence_kit::{IsolationLevel, SchemaKitRenameOutcome, Storage, TypedValue};
use uuid::Uuid;
use crate::common;
use common::uncached_sqlite_storage;

use super::support_layouts::*;
use super::support_renames::*;


#[test]
fn sqlite_rename_moves_table_ownership_so_migrate_under_new_id_replaces_declaration() {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    let outcome = storage
        .rename_schema_kit("OldKit", "NewKit")
        .expect("rename OldKit to NewKit");
    assert_eq!(outcome, SchemaKitRenameOutcome::Renamed { version: 1 });
    crate::admitted::sqlite(&storage, &layout_v2("NewKit"))
        .expect("migrate NewKit to v2: add payload_id");

    let payload = Uuid::new_v4();
    let (queried, snapshotted) = insert_and_read_payload(&*storage, payload);
    assert_eq!(
        (queried, snapshotted),
        (Some(TypedValue::Uuid(payload)), Some(TypedValue::Uuid(payload))),
        "after the rename NewKit owns drawers, so its migrate must replace the declaration: \
         payload_id must read as Uuid through query and the inventory snapshot"
    );
}

#[test]
fn sqlite_rename_inside_transaction_moves_ownership_before_commit() {
    let storage = uncached_sqlite_storage!();
    storage.open(&layout_v1("OldKit")).expect("open OldKit v1");
    let mut renamed = None;
    storage
        .transaction(IsolationLevel::Serializable, &mut |_| {
            renamed = Some(storage.rename_schema_kit("OldKit", "NewKit")?);
            crate::admitted::sqlite(&storage, &layout_v2("NewKit"))
        })
        .expect("the rename and the migrate commit together");
    assert_eq!(renamed, Some(SchemaKitRenameOutcome::Renamed { version: 1 }));

    let payload = Uuid::new_v4();
    let (queried, snapshotted) = insert_and_read_payload(&*storage, payload);
    assert_eq!(
        (queried, snapshotted),
        (Some(TypedValue::Uuid(payload)), Some(TypedValue::Uuid(payload))),
        "after the commit NewKit owns drawers: payload_id must read as Uuid through query \
         and the inventory snapshot"
    );
}

#[test]
fn sqlite_rolled_back_rename_leaves_table_ownership_with_old_id() {
    let payload = Uuid::new_v4();

    let new_id = storage_after_rolled_back_rename();
    super::assert_refused_then_seed_row(&new_id, &layout_v2("NewKit"));
    crate::admitted::sqlite(&new_id, &layout_v2("NewKit"))
        .expect("migrate NewKit to v2");
    let (queried, snapshotted) = insert_and_read_payload(&*new_id, payload);
    assert_ne!(
        queried,
        Some(TypedValue::Uuid(payload)),
        "NewKit must not own drawers after the rollback, so its migrate must not replace \
         the declaration (queried payload_id: {queried:?})"
    );
    assert_ne!(
        snapshotted,
        Some(TypedValue::Uuid(payload)),
        "NewKit must not own drawers after the rollback, so its migrate must not replace \
         the declaration (snapshot payload_id: {snapshotted:?})"
    );

    let old_id = storage_after_rolled_back_rename();
    crate::admitted::sqlite(&old_id, &layout_v2("OldKit"))
        .expect("migrate OldKit to v2");
    let (queried, snapshotted) = insert_and_read_payload(&*old_id, payload);
    assert_eq!(
        (queried, snapshotted),
        (Some(TypedValue::Uuid(payload)), Some(TypedValue::Uuid(payload))),
        "OldKit still owns drawers after the rollback, so its migrate must replace the declaration"
    );
}

#[test]
fn sqlite_rolled_back_inner_level_rename_leaves_table_ownership_with_old_id() {
    let payload = Uuid::new_v4();

    let new_id = storage_after_rolled_back_inner_level_rename();
    super::assert_refused_then_seed_row(&new_id, &layout_v2("NewKit"));
    crate::admitted::sqlite(&new_id, &layout_v2("NewKit"))
        .expect("migrate NewKit to v2");
    let (queried, snapshotted) = insert_and_read_payload(&*new_id, payload);
    assert_ne!(
        queried,
        Some(TypedValue::Uuid(payload)),
        "NewKit must not own drawers after the inner rollback, so its migrate must not replace \
         the declaration (queried payload_id: {queried:?})"
    );
    assert_ne!(
        snapshotted,
        Some(TypedValue::Uuid(payload)),
        "NewKit must not own drawers after the inner rollback, so its migrate must not replace \
         the declaration (snapshot payload_id: {snapshotted:?})"
    );

    let old_id = storage_after_rolled_back_inner_level_rename();
    crate::admitted::sqlite(&old_id, &layout_v2("OldKit"))
        .expect("migrate OldKit to v2");
    let (queried, snapshotted) = insert_and_read_payload(&*old_id, payload);
    assert_eq!(
        (queried, snapshotted),
        (Some(TypedValue::Uuid(payload)), Some(TypedValue::Uuid(payload))),
        "OldKit still owns drawers after the inner rollback, so its migrate must replace the declaration"
    );
}
