extern crate sqlcipher;

#[test]
fn linked_sqlite_version_number_matches_vendored() {
    let _engine = crate::conformance::open_gated(":memory:");
    let expected = sqlcipher::vendored_engine_version().sqlite_version_number;
    assert_eq!(
        rusqlite::version_number(),
        expected,
        "the linked SQLite is not the vendored {expected}: a bundled* rusqlite feature in the crate \
         graph links libsqlite3-sys's own engine instead of the vendored SQLCipher"
    );
}

#[test]
fn linked_sqlcipher_cipher_version_matches_vendored() {
    let expected = sqlcipher::vendored_engine_version().cipher_version;
    let conn = crate::conformance::open_gated(":memory:");
    let cipher_version: Option<String> = conn
        .query_row("PRAGMA cipher_version", [], |row| row.get(0))
        .expect("PRAGMA cipher_version must return a row: the linked engine is not SQLCipher");
    let cipher_version = cipher_version.expect("PRAGMA cipher_version returned NULL");
    assert_eq!(
        cipher_version, expected,
        "the linked SQLCipher is not the vendored build: a bundled* rusqlite feature in the crate \
         graph links libsqlite3-sys's own SQLCipher"
    );
}
