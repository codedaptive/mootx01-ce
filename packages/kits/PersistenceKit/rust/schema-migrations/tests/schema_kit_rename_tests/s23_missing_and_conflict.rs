// codechi:test zit

use persistence_kit::{IsolationLevel, SchemaKitRenameOutcome, Storage, TypedValue};
use uuid::Uuid;
use crate::common;
use common::uncached_sqlite_storage;

use super::support_layouts::*;
use super::support_renames::*;


#[test]
fn sqlite_no_row_and_conflict_renames_move_no_table_ownership() {
    let payload = Uuid::new_v4();

    let no_row_target = storage_after_no_row_rename();
    super::assert_refused_then_seed_row(&no_row_target, &layout_v2("NewKit"));
    crate::admitted::sqlite(&no_row_target, &layout_v2("NewKit"))
        .expect("migrate NewKit to v2");
    let (queried, snapshotted) = insert_and_read_payload(&*no_row_target, payload);
    assert_ne!(
        queried,
        Some(TypedValue::Uuid(payload)),
        "NoRow rename: NewKit must not own drawers (queried payload_id: {queried:?})"
    );
    assert_ne!(
        snapshotted,
        Some(TypedValue::Uuid(payload)),
        "NoRow rename: NewKit must not own drawers (snapshot payload_id: {snapshotted:?})"
    );

    let no_row_owner = storage_after_no_row_rename();
    super::assert_refused_then_seed_row(&no_row_owner, &layout_v2("OldKit"));
    crate::admitted::sqlite(&no_row_owner, &layout_v2("OldKit"))
        .expect("migrate OldKit to v2");
    let (queried, snapshotted) = insert_and_read_payload(&*no_row_owner, payload);
    assert_eq!(
        (queried, snapshotted),
        (Some(TypedValue::Uuid(payload)), Some(TypedValue::Uuid(payload))),
        "NoRow rename: OldKit must still own drawers"
    );

    let conflict_target = storage_after_conflict_rename();
    crate::admitted::sqlite(&conflict_target, &layout_v2("NewKit"))
        .expect("migrate NewKit to v2");
    let (queried, snapshotted) = insert_and_read_payload(&*conflict_target, payload);
    assert_ne!(
        queried,
        Some(TypedValue::Uuid(payload)),
        "Conflict rename: NewKit must not own drawers (queried payload_id: {queried:?})"
    );
    assert_ne!(
        snapshotted,
        Some(TypedValue::Uuid(payload)),
        "Conflict rename: NewKit must not own drawers (snapshot payload_id: {snapshotted:?})"
    );

    let conflict_owner = storage_after_conflict_rename();
    crate::admitted::sqlite(&conflict_owner, &layout_v2("OldKit"))
        .expect("migrate OldKit to v2");
    let (queried, snapshotted) = insert_and_read_payload(&*conflict_owner, payload);
    assert_eq!(
        (queried, snapshotted),
        (Some(TypedValue::Uuid(payload)), Some(TypedValue::Uuid(payload))),
        "Conflict rename: OldKit must still own drawers"
    );
}
