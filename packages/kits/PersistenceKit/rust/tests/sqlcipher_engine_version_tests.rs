// codechi:test rit
use rusqlite::Connection;

use sqlcipher::vendored_engine_version;

fn first_text(conn: &Connection, sql: &str) -> String {
    conn.query_row(sql, [], |row| row.get::<_, String>(0))
        .unwrap_or_else(|e| panic!("`{sql}` must answer on the linked engine: {e}"))
}

fn open_memory() -> Connection {
    persistence_kit::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("open :memory: connection")
}

#[test]
fn memory_connection_reports_the_vendored_sqlcipher_version() {
    let expected = vendored_engine_version();
    let got = first_text(&open_memory(), "PRAGMA cipher_version");
    assert_eq!(
        got, expected.cipher_version,
        "PRAGMA cipher_version must equal CIPHER_VERSION_NUMBER and CIPHER_VERSION_BUILD of the \
         vendored copy at packages/libs/SQLCipher/Sources/SQLCipher/sqlite3.c"
    );
}

#[test]
fn memory_connection_reports_the_vendored_sqlite_version() {
    let expected = vendored_engine_version();
    let got = first_text(&open_memory(), "SELECT sqlite_version()");
    assert_eq!(
        got, expected.sqlite_version,
        "sqlite_version() must equal SQLITE_VERSION of the vendored copy at \
         packages/libs/SQLCipher/Sources/SQLCipher/include/sqlite3.h"
    );
}

#[test]
fn rusqlite_library_version_is_the_vendored_sqlite_version() {
    let expected = vendored_engine_version();
    assert_eq!(
        rusqlite::version(),
        expected.sqlite_version,
        "rusqlite::version() (sqlite3_libversion) must equal SQLITE_VERSION of the vendored copy at \
         packages/libs/SQLCipher/Sources/SQLCipher/include/sqlite3.h"
    );
    assert_eq!(
        rusqlite::version_number(),
        expected.sqlite_version_number,
        "rusqlite::version_number() (sqlite3_libversion_number) must equal SQLITE_VERSION_NUMBER of \
         the vendored copy at packages/libs/SQLCipher/Sources/SQLCipher/include/sqlite3.h"
    );
}
