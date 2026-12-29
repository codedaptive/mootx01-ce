// Shared SQLite IN-list fixtures.
use persistence_kit::{BackendConfiguration, Column, ColumnDeclaration, EstateConfiguration, SchemaDeclaration, SqliteStorage, Storage, TableDeclaration, TypedValue};
use std::collections::BTreeMap;
use std::sync::OnceLock;
use uuid::Uuid;
use super::{ScratchDir, Scratched};

// One value beyond SQLite's 32,766-variable ceiling.
pub const ROWS: usize = 32_767;

pub fn storage_at(path: String) -> SqliteStorage {
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    ))
    .expect("open sqlite");
    storage
        .migrate(&SchemaDeclaration::new(
            "InListKit",
            1,
            vec![TableDeclaration::new(
                "items",
                vec![
                    ColumnDeclaration::text("key"),
                    ColumnDeclaration::text("state"),
                ],
                vec!["key".to_string()],
            )],
        ))
        .expect("migrate");
    storage
}

pub fn seeded_storage(count: usize) -> Scratched<SqliteStorage> {
    static TEMPLATES: OnceLock<BTreeMap<usize, Vec<u8>>> = OnceLock::new();
    let scratch = ScratchDir::new("pk-in-list");
    let path = scratch.file("estate.sqlite3");
    if count != 0 {
        let templates = TEMPLATES.get_or_init(|| {
            let template_dir = ScratchDir::new("pk-in-list-template");
            let template = template_dir.file("template.sqlite3");
            // Materialize a plaintext fixture before the estate opener chooses
            // its key, so the raw fixture INSERT uses the same TEXT cell encoding.
            persistence_kit::sqlite_open_v2(&template, rusqlite::OpenFlags::default())
                .expect("SQLite initialization")
                .expect("open template")
                .execute_batch("PRAGMA user_version = 0")
                .expect("materialize template");
            storage_at(template.clone()).close().expect("close template schema");
            let connection = persistence_kit::sqlite_open_v2(&template, rusqlite::OpenFlags::default())
                .expect("SQLite initialization")
                .expect("open template for seeding");
            let mut images = BTreeMap::new();
            let mut previous = 0;
            for count in [ROWS] {
                // RowStore::insert binds these two values as TEXT and adds no
                // stored columns. No setup observer is subscribed to these rows.
                connection.execute(
                    "WITH RECURSIVE seq(i) AS (
                        SELECT ?1 UNION ALL SELECT i + 1 FROM seq WHERE i + 1 < ?2
                     ) INSERT INTO items (\"key\", \"state\") SELECT 'k' || i, 'new' FROM seq",
                    rusqlite::params![i64::try_from(previous).expect("row index fits i64"), i64::try_from(count).expect("row count fits i64")],
                ).expect("seed template");
                connection.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
                    .expect("checkpoint template before copying");
                images.insert(count, std::fs::read(&template).expect("read template image"));
                previous = count;
            }
            images
        });
        std::fs::write(&path, &templates[&count]).expect("copy seeded template");
    }
    Scratched::new(storage_at(path), scratch)
}

pub fn key_values(count: usize) -> Vec<TypedValue> {
    (0..count).map(|i| TypedValue::Text(format!("k{i}"))).collect()
}

pub fn key_column() -> Column {
    Column::new("items", "key")
}

