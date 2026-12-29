// codechi:test rit
use rusqlite::Connection;

extern crate sqlcipher;

fn open_linked_engine() -> Connection {
    persistence_kit::encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialisation refused")
        .expect("open the in-memory connection on the linked engine")
}

#[test]
fn linked_sqlite_version_number_is_the_vendored_one() {
    let _engine = open_linked_engine();
    let expected = sqlcipher::vendored_engine_version().sqlite_version_number;
    assert_eq!(
        rusqlite::version_number(),
        expected,
        "the linked SQLite is {}, the vendored sqlite3.h declares {expected}: a bundled* rusqlite \
         feature in the crate graph links libsqlite3-sys's own engine",
        rusqlite::version_number()
    );
}

#[test]
fn linked_sqlcipher_cipher_version_is_the_vendored_one() {
    let conn = open_linked_engine();
    let expected = sqlcipher::vendored_engine_version().cipher_version;
    let cipher_version: Option<String> = conn
        .query_row("PRAGMA cipher_version", [], |row| row.get(0))
        .expect("PRAGMA cipher_version must return a row: the linked engine is not SQLCipher");
    let cipher_version = cipher_version.expect("PRAGMA cipher_version returned NULL");
    assert_eq!(
        cipher_version, expected,
        "the linked SQLCipher reports {cipher_version:?}, the vendored sqlite3.c declares \
         {expected:?}: a bundled* rusqlite feature in the crate graph links libsqlite3-sys's own \
         SQLCipher"
    );
}
