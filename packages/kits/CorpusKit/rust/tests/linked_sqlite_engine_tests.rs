// codechi:test rit
extern crate sqlcipher;

use rusqlite::Connection;

fn open_linked_engine() -> Connection {
    persistence_kit::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("sqlite initialisation refused")
        .expect("open the in-memory connection on the linked engine")
}

#[test]
fn linked_sqlite_version_number_matches_vendored_amalgamation() {
    let _engine = open_linked_engine();
    let expected = sqlcipher::vendored_engine_version().sqlite_version_number;
    assert_eq!(
        rusqlite::version_number(),
        expected,
        "the linked SQLite is not the vendored amalgamation's: a bundled-sqlcipher* rusqlite \
         feature in the crate graph links libsqlite3-sys's own engine"
    );
}

#[test]
fn linked_sqlcipher_cipher_version_matches_vendored_amalgamation() {
    let conn = open_linked_engine();
    let cipher_version: Option<String> = conn
        .query_row("PRAGMA cipher_version", [], |row| row.get(0))
        .expect("PRAGMA cipher_version must return a row: the linked engine is not SQLCipher");
    let cipher_version = cipher_version.expect("PRAGMA cipher_version returned NULL");
    let expected = sqlcipher::vendored_engine_version().cipher_version;
    assert_eq!(
        cipher_version, expected,
        "the linked SQLCipher is not the vendored amalgamation's: a bundled-sqlcipher* rusqlite \
         feature in the crate graph links libsqlite3-sys's own SQLCipher"
    );
}
