use persistence_kit::StorageError;

#[test]
fn frozen_schema_requires_migration_display_names_the_kit_and_the_upgrade() {
    let refusal = StorageError::FrozenSchemaRequiresMigration {
        kit_id: "CorpusKit".into(),
        stored_version: 2,
        declared_version: 3,
    };
    assert_eq!(refusal.to_string(), "frozen schema requires migration: CorpusKit; run mootx01 upgrade");
}
