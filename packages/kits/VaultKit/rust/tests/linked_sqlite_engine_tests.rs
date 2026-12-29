// codechi:test rit
use rusqlite::Connection;

const BUNDLED_ENGINE_REASON: &str = "a bundled-sqlcipher rusqlite feature in the crate graph links \
     libsqlite3-sys's own engine instead of the vendored one";

fn open_linked_engine() -> Connection {
    persistence_kit::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed")
        .expect("open the in-memory connection on the linked engine")
}

#[test]
fn linked_sqlite_version_number_matches_vendored_amalgamation() {
    let _engine = open_linked_engine();
    let vendored = sqlcipher::vendored_engine_version();
    let linked = rusqlite::version_number();
    assert_eq!(
        linked, vendored.sqlite_version_number,
        "the linked SQLite version number {linked} is not the vendored SQLITE_VERSION_NUMBER \
         {}: {BUNDLED_ENGINE_REASON}",
        vendored.sqlite_version_number
    );
}

#[test]
fn linked_sqlcipher_cipher_version_matches_vendored_amalgamation() {
    let vendored = sqlcipher::vendored_engine_version();
    let conn = open_linked_engine();
    let linked: Option<String> = conn
        .query_row("PRAGMA cipher_version", [], |row| row.get(0))
        .expect("PRAGMA cipher_version must return a row: the linked engine is not SQLCipher");
    let linked = linked.expect("PRAGMA cipher_version returned NULL");
    assert_eq!(
        linked, vendored.cipher_version,
        "the linked SQLCipher reports {linked:?}, not the vendored cipher version {:?}: \
         {BUNDLED_ENGINE_REASON}",
        vendored.cipher_version
    );
}
