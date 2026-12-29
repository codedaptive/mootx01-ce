//! The S-88 and S-89 checks: no new table after a failed first hop, the committed layout after a later one.

use persistence_kit::{Storage, StoragePredicate, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support_records::*;
use super::support_hop_targets::*;

/// The state T1 requires after the first hop fails, whether or not the owner
/// commits: the ledger stays at version 1, `side_table` is not there (an insert
/// into it is refused and a read of it fails), and `records` keeps its row without
/// the columns the failed hop added.
pub(super) fn assert_first_hop_left_no_new_table(storage: &dyn Storage) {
    assert_eq!(
        storage.current_schema_version_for(OWNER_KIT).unwrap(),
        1,
        "the ledger stays at version 1"
    );
    assert!(
        storage.row_store().insert("side_table", side_table_row()).is_err(),
        "an insert into side_table is refused after the failed first hop"
    );
    assert_table_absent(storage, "side_table");
    assert_records_lack(storage, &["score", "ref_id"], 1);
}

/// The state T2 requires after the 2 -> 3 hop fails, the 1 -> 2 hop having
/// committed: the ledger stays at version 2, `linked` holds a uuid `ref_id` that
/// reads back as a uuid, `records.ref_id` (added by the committed hop) reads back
/// as a uuid after an update, `records` keeps its base `id` and `name` columns, and
/// no stored `records` row carries `score` or `tag`.
pub(super) fn assert_later_hop_kept_committed_layout(storage: &dyn Storage) {
    assert_eq!(
        storage.current_schema_version_for(OWNER_KIT).unwrap(),
        2,
        "the ledger stays at the committed version 2"
    );

    let linked_ref = Uuid::from_u128(0x1111_2222_3333_4444_5555_6666_7777_8888);
    storage
        .row_store()
        .insert(
            "linked",
            BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
                ("ref_id".to_string(), TypedValue::Uuid(linked_ref)),
            ]),
        )
        .expect("insert linked with a uuid ref_id");
    let linked = storage
        .row_store()
        .query("linked", None, &[], None, None)
        .expect("query linked");
    assert_eq!(linked.len(), 1, "linked holds the inserted row");
    assert_eq!(
        linked[0].values.get("ref_id"),
        Some(&TypedValue::Uuid(linked_ref)),
        "linked.ref_id reads back as a uuid"
    );

    let records_ref = Uuid::from_u128(0x9999_aaaa_bbbb_cccc_dddd_eeee_ffff_0000);
    let updated = storage
        .row_store()
        .update(
            "records",
            BTreeMap::from([("ref_id".to_string(), TypedValue::Uuid(records_ref))]),
            &StoragePredicate::IsTrue,
        )
        .expect("update records.ref_id");
    assert_eq!(updated, 1, "the seeded records row takes the new ref_id");
    let records = storage
        .row_store()
        .query("records", None, &[], None, None)
        .expect("query records");
    assert_eq!(records.len(), 1, "records holds the seeded row");
    assert_eq!(
        records[0].values.get("ref_id"),
        Some(&TypedValue::Uuid(records_ref)),
        "records.ref_id, added by the committed hop, reads back as a uuid"
    );
    assert_eq!(
        records[0].values.get("name"),
        Some(&TypedValue::Text("seed".to_string())),
        "records.name, a column of the base layout, still reads back"
    );
    assert!(
        records[0].values.contains_key("id"),
        "records.id, the primary key of the base layout, still reads back"
    );
    assert_records_lack(storage, &["score", "tag"], 1);
}
