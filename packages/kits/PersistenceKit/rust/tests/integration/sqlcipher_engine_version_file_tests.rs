use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use rusqlite::Connection;
use uuid::Uuid;

use crate::common;
use sqlcipher::vendored_engine_version;

fn first_text(conn: &Connection, sql: &str) -> String {
    conn.query_row(sql, [], |row| row.get::<_, String>(0))
        .unwrap_or_else(|e| panic!("`{sql}` must answer on the linked engine: {e}"))
}

#[test]
fn sqlite_storage_file_reports_the_vendored_engine_version() {
    let expected = vendored_engine_version();
    let dir = common::ScratchDir::new("pk-sqlcipher-engine");
    let path = dir.file("estate.sqlite3");
    let _storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.clone(),
            busy_timeout_secs: 5.0,
        },
    ))
    .expect("SqliteStorage::new must succeed");

    let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("raw connection to the storage's file");

    let cipher = first_text(&conn, "PRAGMA cipher_version");
    assert_eq!(
        cipher, expected.cipher_version,
        "PRAGMA cipher_version on a SqliteStorage file must equal CIPHER_VERSION_NUMBER and \
         CIPHER_VERSION_BUILD of the vendored copy at packages/libs/SQLCipher/Sources/SQLCipher/sqlite3.c"
    );

    let sqlite = first_text(&conn, "SELECT sqlite_version()");
    assert_eq!(
        sqlite, expected.sqlite_version,
        "sqlite_version() on a SqliteStorage file must equal SQLITE_VERSION of the vendored copy at \
         packages/libs/SQLCipher/Sources/SQLCipher/include/sqlite3.h"
    );
}
