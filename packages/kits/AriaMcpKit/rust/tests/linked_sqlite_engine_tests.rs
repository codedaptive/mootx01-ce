// codechi:test rit
use sqlcipher::vendored_engine_version;
use crate::scratch;

use rusqlite::Connection;
use scratch::ScratchDir;

/// The 16-byte header every plaintext SQLite database file starts with.
const PLAINTEXT_SQLITE_HEADER: &[u8; 16] = b"SQLite format 3\0";

/// Opens the in-memory connection the engine assertions run on. An in-memory database needs no
/// file, key or directory, so the check does not depend on any fixture. It opens through
/// PersistenceKit's `sqlite_open_v2`, so the process-wide SQLite initialization gate runs before
/// the engine is used; a refused initialization fails here with the typed `StorageError`.
fn open_linked_engine() -> Connection {
    persistence_kit::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization refused on the linked engine")
        .expect("open the in-memory connection on the linked engine")
}

#[test]
fn linked_sqlite_version_number_is_the_vendored_declared_version() {
    let _engine = open_linked_engine();
    let declared = vendored_engine_version().sqlite_version_number;
    assert_eq!(
        rusqlite::version_number(),
        declared,
        "the linked SQLite is not the vendored amalgamation's declared version: a \
         bundled-sqlcipher* rusqlite feature in the crate graph links libsqlite3-sys's own engine \
         instead of the vendored SQLCipher amalgamation"
    );
}

#[test]
fn linked_sqlcipher_cipher_version_is_the_vendored_declared_version() {
    let conn = open_linked_engine();
    let cipher_version: Option<String> = conn
        .query_row("PRAGMA cipher_version", [], |row| row.get(0))
        .expect("PRAGMA cipher_version must return a row: the linked engine is not SQLCipher");
    let cipher_version = cipher_version.expect("PRAGMA cipher_version returned NULL");
    let declared = vendored_engine_version().cipher_version;
    assert_eq!(
        cipher_version, declared,
        "the linked SQLCipher reports a cipher_version other than the vendored declared \
         CIPHER_VERSION_NUMBER and CIPHER_VERSION_BUILD: a bundled-sqlcipher* rusqlite feature in \
         the crate graph links libsqlite3-sys's own SQLCipher"
    );
}

/// The encrypted export, reached directly through PersistenceKit's `estate_migration` (this crate
/// does not re-export it), passes EstateEncryption's engine gate and writes a ciphertext copy. The
/// gate is the export's first step, so on the older engine this fails with the SQLite-floor refusal
/// before the source is read.
#[test]
fn export_encrypted_copy_through_persistence_kit_passes_the_engine_floor() {
    let scratch = ScratchDir::new("aria-mcp-linked-engine");
    let source = scratch.join("plain.sqlite3");
    let destination = scratch.join("encrypted.sqlite3");
    {
        let conn = persistence_kit::sqlite_open_v2(&source, rusqlite::OpenFlags::default())
            .expect("SQLite initialization refused for the plaintext source estate")
            .expect("create the plaintext source estate");
        conn.execute_batch(
            "CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL);
             INSERT INTO notes (body) VALUES ('linked engine probe');",
        )
        .expect("write the plaintext source estate");
    }
    let key = [0x5Au8; 32];

    let result =
        persistence_kit::estate_migration::export_encrypted_copy(&source, &destination, &key);
    if let Err(error) = &result {
        panic!("export_encrypted_copy through persistence_kit failed: {error}");
    }

    let written = std::fs::read(&destination).expect("read the exported copy");
    assert!(
        !written.starts_with(PLAINTEXT_SQLITE_HEADER),
        "the exported copy starts with the plaintext SQLite header: it was not encrypted"
    );
}
