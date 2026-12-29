// codechi:test zut
use super::InMemoryStorage;
use crate::error::StorageError;
use crate::schema::SchemaDeclaration;
use crate::storage::Storage;
use uuid::Uuid;

#[test]
fn open_existing_refuses_a_stored_kit_version_other_than_the_declared_one() {
    type Attach = fn(&InMemoryStorage, &SchemaDeclaration) -> Result<(), StorageError>;
    let frozen = |stored_version| StorageError::FrozenSchemaRequiresMigration {
        kit_id: "legacy".to_string(),
        stored_version,
        declared_version: 3,
    };
    let above = StorageError::SchemaMismatch { expected: 3, actual: 4 };
    let rows: [(&str, Attach, Option<i32>, Result<(), StorageError>); 7] = [
        ("open_existing below", |s, d| s.open_existing(d), Some(2), Err(frozen(2))),
        ("open_existing above", |s, d| s.open_existing(d), Some(4), Err(above.clone())),
        ("open_existing no ledger", |s, d| s.open_existing(d), None, Err(frozen(0))),
        ("open_existing equal", |s, d| s.open_existing(d), Some(3), Ok(())),
        ("for_upgrade below", |s, d| s.open_existing_for_upgrade(d), Some(2), Err(frozen(2))),
        ("for_upgrade above", |s, d| s.open_existing_for_upgrade(d), Some(4), Err(above.clone())),
        ("for_upgrade equal", |s, d| s.open_existing_for_upgrade(d), Some(3), Ok(())),
    ];
    for (case, attach, stored, expected) in rows {
        let storage = InMemoryStorage::with_estate(Uuid::new_v4());
        if let Some(version) = stored {
            storage.open(&SchemaDeclaration::new("legacy", version, vec![])).expect("stamp the kit");
        }
        assert_eq!(attach(&storage, &SchemaDeclaration::new("legacy", 3, vec![])), expected, "{case}");
        assert_eq!(storage.current_schema_version_for("legacy"), Ok(stored.unwrap_or(0)), "{case}");
    }
}
