//! The S-23 and S-50 layouts: base tables, v1 and v2, the payload round trip, the ledger and declaration checks.

use persistence_kit::{
    ColumnDeclaration, InventorySnapshotLimits, Migration, SchemaDeclaration, SchemaOperation,
    Storage, StorageError, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

/// The physical layout the S-23 tests share: `drawers` and `nodes`, each keyed
/// by a uuid `id`. The inventory snapshot reads both tables, so both are declared.
pub(super) fn base_tables() -> Vec<TableDeclaration> {
    vec![
        TableDeclaration::new(
            "drawers",
            vec![ColumnDeclaration::uuid("id")],
            vec!["id".to_string()],
        ),
        TableDeclaration::new(
            "nodes",
            vec![ColumnDeclaration::uuid("id")],
            vec!["id".to_string()],
        ),
    ]
}

/// `kit_id` at version 1 over `base_tables`, with no migration hops.
pub(super) fn layout_v1(kit_id: &str) -> SchemaDeclaration {
    SchemaDeclaration::new(kit_id, 1, base_tables())
}

/// The changed layout: `drawers` gains a nullable uuid `payload_id` through the
/// 1 -> 2 AddColumn hop. The ladder starts at version 0 so that a kit with no
/// ledger row can run it too. The 0 -> 1 hop is empty and only stamps version 1.
pub(super) fn layout_v2(kit_id: &str) -> SchemaDeclaration {
    let payload_column = ColumnDeclaration::uuid("payload_id").nullable();
    SchemaDeclaration::new(
        kit_id,
        2,
        vec![
            TableDeclaration::new(
                "drawers",
                vec![ColumnDeclaration::uuid("id"), payload_column.clone()],
                vec!["id".to_string()],
            ),
            TableDeclaration::new(
                "nodes",
                vec![ColumnDeclaration::uuid("id")],
                vec!["id".to_string()],
            ),
        ],
    )
    .with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![SchemaOperation::AddColumn {
                table: "drawers".to_string(),
                column: payload_column,
            }],
        },
    ])
}

/// The error a test block returns to roll its level back.
pub(super) fn deliberate_rollback() -> StorageError {
    StorageError::BackendError {
        underlying: "deliberate rollback in an S-23 test".to_string(),
    }
}

/// Insert one `drawers` row whose `payload_id` is `payload_id`, then read it back
/// two ways: through `query`, and through the inventory snapshot. Returns the
/// decoded `payload_id` from each read.
pub(super) fn insert_and_read_payload(
    storage: &dyn Storage,
    payload_id: Uuid,
) -> (Option<TypedValue>, Option<TypedValue>) {
    storage
        .row_store()
        .insert(
            "drawers",
            BTreeMap::from([
                ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
                ("payload_id".to_string(), TypedValue::Uuid(payload_id)),
            ]),
        )
        .expect("insert drawer with payload_id");
    let found = storage
        .row_store()
        .query("drawers", None, &[], None, None)
        .expect("query drawers");
    assert_eq!(found.len(), 1, "drawers: the inserted row is present");
    let snapshot = storage
        .capture_inventory_snapshot(InventorySnapshotLimits::production())
        .expect("capture inventory snapshot");
    assert_eq!(snapshot.drawers.len(), 1, "inventory: the drawer row is present");
    (
        found[0].values.get("payload_id").cloned(),
        snapshot.drawers[0].values.get("payload_id").cloned(),
    )
}

/// After a rename's level rolls back: `OldKit` holds its ledger row at version 1
/// and `NewKit` holds none.
pub(super) fn assert_ledger_rolled_back(storage: &dyn Storage) {
    assert_eq!(
        storage.current_schema_version_for("OldKit").unwrap(),
        1,
        "rollback restores the OldKit ledger row"
    );
    assert_eq!(
        storage.current_schema_version_for("NewKit").unwrap(),
        0,
        "rollback leaves no NewKit ledger row"
    );
}

/// A snapshot selects declared columns explicitly. A stale post-migration
/// declaration therefore fails even though SQLite has rolled its DDL back.
pub(super) fn assert_base_declarations(storage: &dyn Storage) {
    let id = Uuid::new_v4();
    storage.row_store().insert(
        "drawers", BTreeMap::from([("id".into(), TypedValue::Uuid(id))]),
    ).expect("insert base drawer after rollback");
    let rows = storage.row_store().query("drawers", None, &[], None, None)
        .expect("query base drawer");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].values.get("id"), Some(&TypedValue::Uuid(id)));
    assert!(!rows[0].values.contains_key("payload_id"));
    let snapshot = storage.capture_inventory_snapshot(InventorySnapshotLimits::production());
    assert!(snapshot.is_ok(),
        "rollback must restore the base column declaration, not select rolled-back payload_id: {snapshot:?}");
    let snapshot = snapshot.unwrap();
    assert_eq!(snapshot.drawers.len(), 1);
    assert_eq!(snapshot.drawers[0].values.get("id"), Some(&TypedValue::Uuid(id)));
    assert!(!snapshot.drawers[0].values.contains_key("payload_id"));
}
