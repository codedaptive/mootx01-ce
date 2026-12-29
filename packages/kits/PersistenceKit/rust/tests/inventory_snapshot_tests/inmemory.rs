// codechi:test zit
//! InMemory inventory snapshots: both tables copied, row and byte limits enforced before a partial copy.

use super::*;

#[test]
fn inmemory_snapshot_copies_both_inventory_tables() {
    let storage = storage();
    storage.row_store().insert("drawers", row("drawer-1")).unwrap();
    storage
        .row_store()
        .insert(
            "nodes",
            BTreeMap::from([("id".to_owned(), TypedValue::Text("node-1".to_owned()))]),
        )
        .unwrap();

    let snapshot = storage
        .capture_inventory_snapshot(InventorySnapshotLimits::production())
        .unwrap();

    assert_eq!(snapshot.drawers.len(), 1);
    assert_eq!(snapshot.nodes.len(), 1);
    assert!(snapshot.serialized_row_bytes() > 0);
}

#[test]
fn inmemory_snapshot_rejects_row_limit_before_returning_a_partial_copy() {
    let storage = storage();
    storage.row_store().insert("drawers", row("drawer-1")).unwrap();
    storage.row_store().insert("drawers", row("drawer-2")).unwrap();

    let error = storage
        .capture_inventory_snapshot(
            InventorySnapshotLimits::new(1, InventorySnapshotLimits::production().max_serialized_bytes())
                .unwrap(),
        )
        .unwrap_err();

    assert!(matches!(
        error,
        InventorySnapshotError::RowLimitExceeded { ref table, limit: 1 } if table == "drawers"
    ));
}

#[test]
fn inmemory_snapshot_rejects_serialized_byte_limit_before_retaining_the_row() {
    let storage = storage();
    storage.row_store().insert("drawers", row("drawer-1")).unwrap();

    let error = storage
        .capture_inventory_snapshot(InventorySnapshotLimits::new(1, 0).unwrap())
        .unwrap_err();

    assert!(matches!(error, InventorySnapshotError::ByteLimitExceeded { limit: 0 }));
}
