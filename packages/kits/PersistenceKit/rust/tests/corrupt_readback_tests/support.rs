//! Corrupt-readback setup: the SQLite storage, the UUID and timestamp schemas, and the raw SQL executor.

use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, ColumnType, EstateConfiguration, SchemaDeclaration,
    SqliteStorage, TableDeclaration,
};
use uuid::Uuid;

// ─────────────────────────────────────────────────────────────────────
// Helpers
// ─────────────────────────────────────────────────────────────────────

pub(super) fn make_sqlite(path: &str) -> SqliteStorage {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    SqliteStorage::new(config).expect("open sqlite storage")
}

pub(super) fn uuid_schema(kit_id: &str) -> SchemaDeclaration {
    SchemaDeclaration::new(
        kit_id,
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::uuid("row_id"),
                ColumnDeclaration::uuid("ref_id"), // the column we corrupt
                ColumnDeclaration::text("label"),
            ],
            vec!["row_id".to_string()],
        )],
    )
}

pub(super) fn timestamp_schema(kit_id: &str) -> SchemaDeclaration {
    SchemaDeclaration::new(
        kit_id,
        1,
        vec![TableDeclaration::new(
            "events",
            vec![
                ColumnDeclaration::uuid("row_id"),
                ColumnDeclaration::new("captured_at", ColumnType::Timestamp),
            ],
            vec!["row_id".to_string()],
        )],
    )
}

/// Execute arbitrary SQL directly against the SQLite file, bypassing the kit.
/// Used exclusively to corrupt stored values for negative-path testing.
pub(super) fn raw_exec(path: &str, sql: &str) {
    let conn = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("raw open");
    conn.execute_batch(sql).expect("raw exec");
}
