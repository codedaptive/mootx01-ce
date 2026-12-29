use crate::common::ScratchDir;
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, SchemaDeclaration, SqliteStorage, Storage, StorageError,
};
use uuid::Uuid;

const CLEAR_LEDGER: &str = "DELETE FROM _storagekit_migrations;";
const NULLABLE_LEDGER: &str = "DROP TABLE _storagekit_migrations; \
    CREATE TABLE _storagekit_migrations (kit_id TEXT PRIMARY KEY, version INTEGER, applied_at TEXT);";

fn storage_with_ledger(dir: &ScratchDir, ledger: &str, rows: &str) -> SqliteStorage {
    let path = dir.file("estate.sqlite");
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 },
    )).expect("construct storage");
    storage.open(&SchemaDeclaration::new("setup", 1, vec![])).expect("open schema");
    let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        .expect("raw open").expect("raw connection");
    conn.execute_batch(ledger).expect("reset ledger");
    if !rows.is_empty() {
        conn.execute_batch(&format!(
            "INSERT INTO _storagekit_migrations (kit_id, version, applied_at) VALUES {rows};"
        )).expect("write ledger rows");
    }
    storage
}

fn current_schema_version(rows: &str, expected: Option<i32>) {
    let dir = ScratchDir::new("pk-current-schema-version");
    let result = storage_with_ledger(&dir, CLEAR_LEDGER, rows).current_schema_version();
    match expected {
        Some(version) => assert_eq!(result, Ok(version)),
        None => assert!(matches!(result, Err(StorageError::BackendError { .. })),
                        "expected BackendError, got {result:?}"),
    }
}

macro_rules! cases {
    ($( $name:ident: $rows:expr => $expected:expr ),* $(,)?) => {
        $(#[test] fn $name() { current_schema_version($rows, $expected); })*
    };
}

cases! {
    integer_maximum: "('a', 3, '2026-01-01'), ('b', 7, '2026-01-01')" => Some(7),
    empty: "" => Some(0),
    text: "('a', 'abc', '2026-01-01')" => None,
    real_maximum: "('a', 3, '2026-01-01'), ('b', 9.5, '2026-01-01')" => None,
    blob: "('a', X'0102', '2026-01-01')" => None,
}

#[test]
fn current_schema_version_checks_every_row() {
    let cases: [(&str, &str, &str, Result<i32, &str>); 6] = [
        ("real below an integer maximum", CLEAR_LEDGER,
         "('a', 2.5, '2026-01-01'), ('b', 7, '2026-01-01')", Err("stored as REAL")),
        ("null row", NULLABLE_LEDGER, "('a', NULL, '2026-01-01')", Err("stored as NULL")),
        ("null below an integer maximum", NULLABLE_LEDGER,
         "('a', NULL, '2026-01-01'), ('b', 7, '2026-01-01')", Err("stored as NULL")),
        ("negative out of range below a valid maximum", CLEAR_LEDGER,
         "('a', -2147483649, '2026-01-01'), ('b', 7, '2026-01-01')", Ok(7)),
        ("single negative row", CLEAR_LEDGER, "('a', -5, '2026-01-01')", Ok(-5)),
        ("largest outside i32", CLEAR_LEDGER,
         "('a', 3, '2026-01-01'), ('b', 2147483648, '2026-01-01')", Err("2147483648")),
    ];
    for (case, ledger, rows, expected) in cases {
        let dir = ScratchDir::new("pk-current-schema-version-rows");
        let result = storage_with_ledger(&dir, ledger, rows).current_schema_version();
        match expected {
            Ok(version) => assert_eq!(result, Ok(version), "{case}"),
            Err(token) => assert!(
                matches!(&result, Err(StorageError::BackendError { underlying })
                    if underlying.rsplit_once(": ").map(|(_, t)| t) == Some(token)),
                "{case}: expected BackendError ending ': {token}', got {result:?}"
            ),
        }
    }
}
