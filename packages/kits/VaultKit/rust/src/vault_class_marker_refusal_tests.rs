use std::collections::BTreeMap;

use persistence_kit::{
    inmemory::InMemoryStorage,
    schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration},
    Storage, StorageError, TypedValue,
};
use uuid::Uuid;

#[test]
fn backfill_refuses_an_older_store() {
    for stored_version in [0, 12] {
        let storage = InMemoryStorage::with_estate(Uuid::new_v4());
        storage.open(&SchemaDeclaration::new(
            "VaultClassRefusalFixture",
            1,
            vec![TableDeclaration::new(
                "vault_class_refusal_fixture",
                vec![
                    ColumnDeclaration::text("id"),
                    ColumnDeclaration::bitmap("operationalBitmap"),
                ],
                vec!["id".to_string()],
            )],
        )).unwrap();
        if stored_version > 0 {
            storage.open(&SchemaDeclaration::new("LocusKit", stored_version, vec![])).unwrap();
        }
        storage.row_store().insert("vault_class_refusal_fixture", BTreeMap::from([
            ("id".to_string(), TypedValue::Text("fixture".to_string())),
            ("operationalBitmap".to_string(), TypedValue::Bitmap(3)),
        ])).unwrap();

        let result = crate::vault_class_marker::backfill(&storage);
        assert_eq!(result, Err(StorageError::FrozenSchemaRequiresMigration {
            kit_id: "LocusKit".to_string(),
            stored_version,
            declared_version: 25,
        }), "stored {stored_version}");
        let rows = storage.row_store().query("vault_class_refusal_fixture", None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1, "stored {stored_version}");
        assert_eq!(rows[0].get("id"), Some(&TypedValue::Text("fixture".to_string())), "stored {stored_version}");
        assert_eq!(rows[0].get("operationalBitmap"), Some(&TypedValue::Bitmap(3)), "stored {stored_version}");
        assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), stored_version, "stored {stored_version}");
    }
}
