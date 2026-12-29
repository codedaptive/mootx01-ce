use locus_kit::schema;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::types::TypedValue;
use persistence_kit::{sqlite_open_v2, Storage, StorageError};
use rusqlite::OpenFlags;
use crate::live_storage_fixture::pg_strings;
pub(crate) use crate::live_storage_fixture::{postgres, sqlite};

pub const INSERTS: [&str; 3] = [
    "INSERT INTO snapshot_registry (snapshot_id, hlc, label, created_at) VALUES ('a', 101, 'first', '2020-01-01T00:00:00Z')",
    "INSERT INTO snapshot_registry (snapshot_id, hlc, label, created_at) VALUES ('b', 202, NULL, '2021-02-02T00:00:00Z')",
    "INSERT INTO snapshot_registry (snapshot_id, hlc, label, created_at) VALUES ('c', 303, 'third', '2022-03-03T00:00:00Z')",
];
pub const ROWS: &str = "SELECT snapshot_id || '|' || CAST(hlc AS TEXT) || '|' || COALESCE(label, '<null>') || '|' || CAST(created_at AS TEXT) FROM snapshot_registry ORDER BY snapshot_id";
pub const EXPECTED_ROWS: &str = "SELECT snapshot_id FROM snapshot_registry WHERE (snapshot_id = 'a' AND hlc = 101 AND label = 'first' AND created_at = '2020-01-01T00:00:00Z') OR (snapshot_id = 'b' AND hlc = 202 AND label IS NULL AND created_at = '2021-02-02T00:00:00Z') OR (snapshot_id = 'c' AND hlc = 303 AND label = 'third' AND created_at = '2022-03-03T00:00:00Z') ORDER BY snapshot_id";
pub const ZEROS: &str = "SELECT snapshot_id FROM snapshot_registry WHERE physical_time = 0 AND logical_count = 0 AND node_id = 0 ORDER BY snapshot_id";
pub const SQLITE_COLUMNS: &str = "SELECT name || '|' || lower(type) || '|' || \"notnull\" || '|' || dflt_value FROM pragma_table_info('snapshot_registry') WHERE name IN ('physical_time', 'logical_count', 'node_id') ORDER BY name";
pub const PG_COLUMNS: &str = "SELECT column_name || '|' || CASE WHEN data_type IN ('integer', 'bigint') THEN 'int' ELSE data_type END || '|' || is_nullable || '|' || split_part(column_default, '::', 1) FROM information_schema.columns WHERE table_schema = 'moot' AND table_name = 'snapshot_registry' AND column_name IN ('physical_time', 'logical_count', 'node_id') ORDER BY column_name";
pub const IDS: [&str; 3] = ["a", "b", "c"];
pub const SQLITE_FACTS: [&str; 3] = ["logical_count|integer|1|0", "node_id|integer|1|0", "physical_time|integer|1|0"];
pub const PG_FACTS: [&str; 3] = ["logical_count|int|NO|0", "node_id|int|NO|0", "physical_time|int|NO|0"];

pub fn declaration(version: i32, future: bool) -> SchemaDeclaration {
    let mut declaration = schema::schema();
    declaration.version = version;
    if version == 24 { declaration.migrations.clear(); }
    let mut columns = vec![ColumnDeclaration::text("snapshot_id"), ColumnDeclaration::hlc("hlc")];
    if future {
        columns.extend(["physical_time", "logical_count", "node_id"].map(|name|
            ColumnDeclaration::int(name).with_default(TypedValue::Int(0))));
    }
    columns.extend([ColumnDeclaration::text("label").nullable(), ColumnDeclaration::timestamp("created_at")]);
    *declaration.tables.iter_mut().find(|table| table.name == "snapshot_registry").unwrap() =
        TableDeclaration::new("snapshot_registry", columns, vec!["snapshot_id".into()]);
    declaration
}

pub fn sqlite_sql(path: &str, sql: &str, read: bool) -> Vec<String> {
    let connection = sqlite_open_v2(path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap().unwrap();
    if !read { connection.execute_batch(sql).unwrap(); return vec![]; }
    let mut statement = connection.prepare(sql).unwrap();
    statement.query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect()
}

pub fn pg_sql(url: &str, sql: &str) -> Vec<String> {
    pg_strings(url, &sql.replace("snapshot_registry", "moot.snapshot_registry"))
}

pub fn pg_columns(url: &str) -> Vec<String> {
    pg_strings(url, PG_COLUMNS)
}

pub fn incomplete(storage: &dyn Storage) {
    assert_eq!(storage.open_existing(&declaration(24, true)), Err(StorageError::ConstraintViolation {
        detail: "frozen schema is incomplete: snapshot_registry".into(),
    }));
}
