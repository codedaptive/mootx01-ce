//! Setup for the index-after-ladder tests: the fixture schemas and the SQLite open and readers.

use super::*;

pub(super) const KIT_ID: &str = "pk_index_after_ladder_rust";
pub(super) const TABLE: &str = "pk_ial_state_rust";
pub(super) const INDEX: &str = "idx_pk_ial_rust_shared_rows_retained";
/// The estate schema every PostgreSQL estate lives in (PERSISTENCEKIT_SPEC,
/// ruling R-10). Written out here rather than read from the crate, as the
/// `postgres_estate_reopen` gate does.
pub(super) const EXPECTED_SCHEMA: &str = "moot";
pub(super) const PROBE_TABLE: &str = "pk_ial_probe_rust";
/// The probe the 1->2 hop runs on SQLite only. It copies the number of
/// `sqlite_master` rows naming the index: 1 when the index already exists at
/// hop time, 0 when it does not.
pub(super) const PROBE_SQL: &str = r#"CREATE TABLE "pk_ial_probe_rust" AS SELECT count(*) AS n FROM sqlite_master WHERE type='index' AND name='idx_pk_ial_rust_shared_rows_retained'"#;
/// The partial-index mask. The test needs only that the predicate names
/// `operational_bitmap`, the column the hop adds; the value is the fixture's.
pub(super) const RETAINED_MASK: i64 = 65537;

/// The kit's table. `with_bitmap` adds the column the 1->2 hop introduces.
pub(super) fn table(with_bitmap: bool) -> TableDeclaration {
    let mut columns = vec![ColumnDeclaration::text("content_id"), ColumnDeclaration::text("payload")];
    if with_bitmap {
        // `bitmap` is Int64 NOT NULL DEFAULT 0, the layout both ports emit for
        // a bitmap column.
        columns.push(ColumnDeclaration::bitmap("operational_bitmap"));
    }
    TableDeclaration::new(TABLE, columns, vec!["content_id".to_string()])
}

/// The partial index: rows whose `operational_bitmap` has every bit of the mask set.
pub(super) fn retained_index() -> IndexDeclaration {
    IndexDeclaration::new(INDEX, TABLE, vec!["content_id".to_string()]).with_predicate(
        StoragePredicate::BitmaskAll { column: Column::new(TABLE, "operational_bitmap"), mask: RETAINED_MASK },
    )
}

pub(super) fn add_bitmap() -> SchemaOperation {
    SchemaOperation::AddColumn {
        table: TABLE.to_string(),
        column: ColumnDeclaration::bitmap("operational_bitmap"),
    }
}

pub(super) fn probe() -> SchemaOperation {
    SchemaOperation::Custom { sqlite: Some(PROBE_SQL.to_string()), postgresql: None }
}

/// Version 1: the table without the bitmap column, no indices, no migrations.
pub(super) fn v1() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT_ID, 1, vec![table(false)])
}

/// Version 2: the table with the bitmap column, the 1->2 hop that adds it, and
/// the partial index when `indexed`.
pub(super) fn v2(indexed: bool) -> SchemaDeclaration {
    let schema = SchemaDeclaration::new(KIT_ID, 2, vec![table(true)]).with_migrations(vec![Migration {
        from_version: 1,
        to_version: 2,
        operations: vec![add_bitmap()],
    }]);
    if indexed {
        schema.with_indices(vec![retained_index()])
    } else {
        schema
    }
}

/// Version 2 indexed, with the SQLite-only probe after the column is added in
/// the same 1->2 hop.
pub(super) fn v2_probed() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT_ID, 2, vec![table(true)])
        .with_migrations(vec![Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![add_bitmap(), probe()],
        }])
        .with_indices(vec![retained_index()])
}

pub(super) fn row(content_id: &str, payload: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("content_id".to_string(), TypedValue::Text(content_id.to_string())),
        ("payload".to_string(), TypedValue::Text(payload.to_string())),
    ])
}

/// A file-backed SQLite estate opened at `schema`, under a fresh estate ID as
/// every start does.
pub(super) fn open_sqlite(path: &str, schema: &SchemaDeclaration) -> SqliteStorage {
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    ))
    .expect("construct sqlite storage");
    storage.open(schema).expect("open estate schema");
    storage
}

/// A read-only connection to the estate file, for schema introspection.
pub(super) fn read_only(path: &str) -> rusqlite::Connection {
    persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("SQLite initialization must succeed")
        .expect("open estate file read-only")
}

/// The stored DDL of `INDEX`, or `None` when `sqlite_master` lists no such index.
pub(super) fn sqlite_index_sql(conn: &rusqlite::Connection) -> Option<String> {
    conn.query_row(
        "SELECT sql FROM sqlite_master WHERE type = 'index' AND name = ?1",
        [INDEX],
        |r| r.get(0),
    )
    .optional()
    .expect("sqlite_master lookup")
}

/// Whether `TABLE` has a column named `column`.
pub(super) fn sqlite_has_column(conn: &rusqlite::Connection, column: &str) -> bool {
    let mut stmt = conn
        .prepare(&format!("SELECT name FROM pragma_table_info('{TABLE}')"))
        .expect("prepare table_info");
    let names: Vec<String> = stmt
        .query_map([], |r| r.get(0))
        .expect("table_info rows")
        .map(|r| r.expect("table_info row"))
        .collect();
    names.iter().any(|n| n == column)
}
