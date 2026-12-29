// codechi:test zit
//! Append-only tables: insert allowed, update and delete refused.

use super::*;

// ----- Append-only tables -----

#[test]
fn append_only_allows_insert_rejects_update_and_delete() {
    let storage = append_only_storage();
    let rs = storage.row_store();
    let id1 = Uuid::new_v4();
    let mut v = BTreeMap::new();
    v.insert("id".to_string(), TypedValue::Uuid(id1));
    v.insert("entry".to_string(), TypedValue::Text("first".into()));
    v.insert("amount".to_string(), TypedValue::Int(100));
    rs.insert("ledger", v).unwrap();

    // UPDATE rejected.
    let mut upd = BTreeMap::new();
    upd.insert("amount".to_string(), TypedValue::Int(999));
    let update_result = rs.update(
        "ledger",
        upd,
        &StoragePredicate::Eq(Column::new("ledger", "id"), TypedValue::Uuid(id1)),
    );
    assert!(matches!(
        update_result,
        Err(persistence_kit::StorageError::AppendOnlyViolation { .. })
    ));

    // DELETE rejected.
    let delete_result = rs.delete(
        "ledger",
        &StoragePredicate::Eq(Column::new("ledger", "id"), TypedValue::Uuid(id1)),
    );
    assert!(matches!(
        delete_result,
        Err(persistence_kit::StorageError::AppendOnlyViolation { .. })
    ));

    // Row intact.
    let count = rs.count("ledger", None).unwrap();
    assert_eq!(count, 1);
    let rows = rs
        .query(
            "ledger",
            Some(&StoragePredicate::Eq(
                Column::new("ledger", "id"),
                TypedValue::Uuid(id1),
            )),
            &[],
            None,
            None,
        )
        .unwrap();
    assert_eq!(rows[0].get("amount"), Some(&TypedValue::Int(100)));
}
