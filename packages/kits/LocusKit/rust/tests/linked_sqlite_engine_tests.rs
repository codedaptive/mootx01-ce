// codechi:test rit
use persistence_kit::sqlite_open_v2;
use rusqlite::Connection;
use sqlcipher::vendored_engine_version;

fn open_linked_engine() -> Connection {
    sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("sqlite initialisation refused before the in-memory open")
        .expect("open the in-memory connection on the linked engine")
}

#[test]
fn linked_sqlite_version_number_matches_vendored_header() {
    let expected = vendored_engine_version().sqlite_version_number;
    let _engine = open_linked_engine();
    let found = rusqlite::version_number();
    assert_eq!(
        found, expected,
        "the linked SQLite reports {found}, the vendored sqlite3.h declares {expected}: a \
         bundled-sqlcipher* rusqlite feature in the crate graph links libsqlite3-sys's own engine"
    );
}

#[test]
fn linked_sqlcipher_cipher_version_matches_vendored_amalgamation() {
    let expected = vendored_engine_version().cipher_version;
    let conn = open_linked_engine();
    let cipher_version: Option<String> = conn
        .query_row("PRAGMA cipher_version", [], |row| row.get(0))
        .expect("PRAGMA cipher_version must return a row: the linked engine is not SQLCipher");
    let found = cipher_version.expect("PRAGMA cipher_version returned NULL");
    assert_eq!(
        found, expected,
        "the linked SQLCipher reports {found:?}, the vendored amalgamation declares \
         {expected:?}: a bundled-sqlcipher* rusqlite feature in the crate graph links \
         libsqlite3-sys's own SQLCipher"
    );
}
