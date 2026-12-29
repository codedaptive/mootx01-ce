//! The SQLite storage the injection tests drive.

/// Helper: open an in-memory SqliteStorage with a simple "items" table.
/// Uses path="" (SQLite in-memory mode) so no temp file is needed.
pub(super) fn make_sqlite_storage() -> persistence_kit::sqlite::SqliteStorage {
    use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
    use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

    let storage = SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: ":memory:".to_string(),
            busy_timeout_secs: 5.0,
        },
    ))
    .expect("SqliteStorage::new must succeed for :memory:");

    let schema = SchemaDeclaration::new(
        "SecurityHardeningSQLiteKit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("label"),
                ColumnDeclaration::bitmap("flags"),
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open schema");
    storage
}
