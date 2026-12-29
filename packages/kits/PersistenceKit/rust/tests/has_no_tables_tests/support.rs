use super::*;

pub(super) const KIT: &str = "tx";

// ─────────────────────────────────────────────────────────────────
// Shared helpers
// ─────────────────────────────────────────────────────────────────

/// A table with a text key and an integer column. The name is the only thing
/// the cases vary.
pub(super) fn table(name: &str) -> TableDeclaration {
    TableDeclaration::new(
        name,
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::int("n")],
        vec!["id".to_string()],
    )
}

/// Kit `tx` at `version` with `tables`.
pub(super) fn schema(version: i32, tables: Vec<TableDeclaration>) -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, version, tables)
}

/// A dataset with one text column, and no primary key.
pub(super) fn dataset_schema(column: &str) -> DatasetSchema {
    DatasetSchema { columns: vec![ColumnDeclaration::text(column)], primary_key_column: None }
}

/// A non-empty audit event. Each call gives a new event ID, so two calls are two events.
pub(super) fn event(i: i64) -> AuditEvent {
    AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: Uuid::nil(),
        row_id: Uuid::new_v4(),
        hlc: HLC { physical_time: 1_790_000_000_000 + i, logical_count: 0, node_id: 1 },
        verb: "capture".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 0,
        after_operational: 0,
        after_provenance: 0,
        before_lattice_anchor: None,
        after_lattice_anchor: 0,
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: "test".into(),
        reason: None,
    }
}

/// The error a block returns to roll its transaction back.
pub(super) fn rolled_back() -> StorageError {
    StorageError::BackendError { underlying: "forced rollback".to_string() }
}

pub(super) fn new_inmemory() -> InMemoryStorage {
    InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory))
}

/// A SQLite storage over `path`, with the present-read cache off.
pub(super) fn sqlite_at(path: &str) -> SqliteStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    config.cache_config = EstateCacheConfig::disabled();
    SqliteStorage::new(config).expect("sqlite storage")
}

/// A PostgreSQL storage on `url`. Each test passes its own database.
pub(super) fn storage_at(url: &str) -> PostgresStorage {
    PostgresStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    ))
    .expect("connect postgres")
}

/// A raw SQLite connection to `path`, opened the way the kit opens its files.
pub(super) fn raw_sqlite(path: &str) -> rusqlite::Connection {
    persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("open the raw SQLite file")
        .expect("open the raw SQLite connection")
}

/// The `type:name` of every `sqlite_master` row of the file at `path`, in name order.
pub(super) fn sqlite_catalog(path: &str) -> Vec<String> {
    let conn = raw_sqlite(path);
    let mut statement = conn
        .prepare("SELECT type || ':' || name FROM sqlite_master ORDER BY name")
        .expect("prepare the catalog read");
    let rows: Vec<String> = statement
        .query_map([], |row| row.get(0))
        .expect("catalog read")
        .map(|row| row.expect("catalog row"))
        .collect();
    rows
}

/// A raw PostgreSQL connection of its own.
pub(super) fn pg_client(url: &str) -> ::postgres::Client {
    ::postgres::Client::connect(url, ::postgres::NoTls).expect("raw PostgreSQL client")
}

/// Runs `sql` on a raw PostgreSQL connection of its own.
pub(super) fn pg_exec(url: &str, sql: &str) {
    pg_client(url).batch_execute(sql).expect("raw PostgreSQL DDL");
}
