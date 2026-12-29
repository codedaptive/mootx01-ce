//! Storage fixtures for the timestamp tests: the items schema and an estate path with it applied.

use super::*;

/// Build the shared `items` schema used by all tests in this module.
pub(super) fn items_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "ts_kit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::text("id"),
                ColumnDeclaration::text("name"),
                ColumnDeclaration::timestamp("ts"),
            ],
            vec!["id".to_string()],
        )],
    )
}

/// The estate path (a guard that removes its scratch directory on drop,
/// pass or fail) and the schema, with the schema already applied. The
/// path is returned so tests can inject raw SQL via `rusqlite::Connection`,
/// then reopen it via `SqliteStorage`.
pub(super) fn ts_storage_path() -> (crate::test_scratch::Scratched<String>, SchemaDeclaration) {
    let scratch = crate::test_scratch::ScratchDir::new("ts_skip");
    let path = scratch.file("estate.sqlite");
    let schema = items_schema();
    // Create + apply schema, then let storage drop so the file is free for raw SQL.
    {
        let config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path.clone(),
                busy_timeout_secs: 5.0,
            },
        );
        let storage = SqliteStorage::new(config).expect("open sqlite");
        storage.open(&schema).expect("apply schema");
    }
    (crate::test_scratch::Scratched::new(path, scratch), schema)
}
