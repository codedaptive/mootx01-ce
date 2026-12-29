#![allow(dead_code)]

use corpus_kit::{CorpusIndexState, CorpusIndexStateStore};
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, SchemaDeclaration,
    SqliteStorage, Storage, TableDeclaration,
};
use rusqlite::OptionalExtension;
use std::sync::Arc;
use uuid::Uuid;

/// The kit id under which the checkpoint schema is recorded in the ledger.
pub(crate) const KIT_ID: &str = "CorpusKitIndexState";

/// The index name the contract fixes. Changing it changes the layout signature.
pub(crate) const INDEX_NAME: &str = "idx_corpus_index_state_shared_rows_retained";

/// `INDEX_BIT_REMOVED | INDEX_BIT_SHARED_ROWS_RETAINED` = (1 << 0) | (1 << 16).
/// Written as a literal in the signature and the SQL below because that is
/// how the layout signature and `sqlite_master` render the predicate.
pub(crate) const RETAINED_MASK: i64 = 65537;

/// The exact line `layout_signature_text` must emit for the index. The
/// `where=` rendering is `("operational_bitmap" & 65537) = 65537`, the
/// `BitmaskAll` literal form from `StoragePredicate::literal_sql`.
pub(crate) const SIGNATURE_LINE: &str = "index=idx_corpus_index_state_shared_rows_retained table=corpus_index_state cols=content_id unique=0 where=(\"operational_bitmap\" & 65537) = 65537";

/// The fragment `sqlite_master.sql` must contain. SQLite stores the DDL text
/// as written, so the WHERE clause appears verbatim.
pub(crate) const WHERE_FRAGMENT: &str = r#"WHERE ("operational_bitmap" & 65537) = 65537"#;

/// The query shape the sweep's bitmask read takes once bound: the mask is a
/// parameter, so the test binds it the same way the store does.
pub(crate) const RETAINED_QUERY: &str =
    r#"SELECT "content_id" FROM "corpus_index_state" WHERE ("operational_bitmap" & ?1) = ?2"#;

/// A fixed instant. Every row carries it so `updated_at` is comparable across
/// the reopen.
pub(crate) const NOW: i64 = 1_700_000_000_000;

/// Opens a SQLite-backed estate storage at `path`.
pub(crate) fn open_sqlite(path: &str) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open sqlite"));
    storage
}

/// A read-only raw connection. Tests inspect the file through it, not through
/// the kit, so the assertions do not depend on the kit's own reads.
pub(crate) fn open_read_only(path: &str) -> rusqlite::Connection {
    persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("sqlite initialisation refused")
        .expect("open read-only")
}

/// One checkpoint row. Only `content_id` and `operational_bitmap` vary per
/// test case; the rest are fixed so the `updated_at` comparison is exact.
pub(crate) fn checkpoint(content_id: &str, operational_bitmap: i64) -> CorpusIndexState {
    CorpusIndexState {
        content_id: content_id.to_string(),
        revision: 2,
        digest: format!("digest-{content_id}"),
        index_version: 1,
        applied_cursor: None,
        updated_at_millis: NOW,
        operational_bitmap,
    }
}

pub(crate) fn populate_pre_index_estate(path: &str) {
    let mut legacy = CorpusIndexStateStore::schema_declaration();
    legacy.version = 4;
    legacy.migrations.retain(|hop| hop.to_version <= 4);
    legacy.indices.clear();
    let storage = open_sqlite(path);
    storage.migrate(&legacy).expect("migrate pre-index declaration");
    let store = CorpusIndexStateStore::new(Arc::clone(&storage));
    for (content_id, bitmap) in [("a", 0), ("b", 1), ("c", RETAINED_MASK), ("d", RETAINED_MASK | 2)] {
        store.advance(&checkpoint(content_id, bitmap)).expect("advance pre-index row");
    }
}

/// The `(tbl_name, sql)` of a named index from `sqlite_master`, or `None` when
/// the index does not exist.
pub(crate) fn index_entry(conn: &rusqlite::Connection, name: &str) -> Option<(String, Option<String>)> {
    conn.query_row(
        r#"SELECT "tbl_name", "sql" FROM "sqlite_master" WHERE "type" = 'index' AND "name" = ?1"#,
        [name],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?)),
    )
    .optional()
    .expect("query sqlite_master")
}

/// Every checkpoint row as `(content_id, operational_bitmap, updated_at)`,
/// ordered by id. `updated_at` is read as a raw value so the comparison does
/// not depend on how the column is typed.
pub(crate) fn raw_rows(conn: &rusqlite::Connection) -> Vec<(String, i64, rusqlite::types::Value)> {
    let mut stmt = conn
        .prepare(r#"SELECT "content_id", "operational_bitmap", "updated_at" FROM "corpus_index_state" ORDER BY "content_id""#)
        .expect("prepare raw rows");
    stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, rusqlite::types::Value>(2)?,
        ))
    })
    .expect("query raw rows")
    .map(|row| row.expect("raw row"))
    .collect()
}

/// The checkpoint schema as a version-1 estate holds it: the v1 table with no
/// `operational_bitmap` column, no `corpus_bitmap_generation` table, no index
/// and no migrations.
pub(crate) fn version_one_declaration() -> SchemaDeclaration {
    SchemaDeclaration::new(
        KIT_ID,
        1,
        vec![TableDeclaration::new(
            "corpus_index_state",
            vec![
                ColumnDeclaration::text("content_id"),
                ColumnDeclaration::int("revision"),
                ColumnDeclaration::text("digest"),
                ColumnDeclaration::int("index_version"),
                ColumnDeclaration::text("applied_cursor").nullable(),
                ColumnDeclaration::timestamp("updated_at"),
            ],
            vec!["content_id".to_string()],
        )],
    )
}
