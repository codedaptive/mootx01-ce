use persistence_kit::pg_test_support::TestDatabase;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::Storage;
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use std::collections::BTreeMap;
use uuid::Uuid;
use super::pg_support::pg_at;

#[test]
fn layout_hop_on_empty_database_then_open_succeeds() {
    let Some(db) = TestDatabase::from_env("layout_hop_on_empty_database_then_open_succeeds") else { return };
    let storage = pg_at(db.url());
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).expect("layout hop on an empty database");
    let schema = SchemaDeclaration::new(
        "LayoutHopLedger",
        1,
        vec![TableDeclaration::new(
            "ledger",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("note")],
            vec!["id".to_string()],
        )
        .append_only()],
    );
    assert_eq!(storage.open(&schema), Ok(()));
    let row = BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
        ("note".to_string(), TypedValue::Text("first".into())),
    ]);
    storage.row_store().insert("ledger", row.clone()).expect("append to the append-only table");
    let stored: Vec<_> = storage.row_store().query("ledger", None, &[], None, None).unwrap().into_iter().map(|r| r.values).collect();
    assert_eq!(stored, vec![row]);
}
