// codechi:test zut
use estate_encryption::SQLITE_VERSION_FLOOR;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A 32-byte raw key as 64 hex digits, the shape `PRAGMA key = "x'...'"` takes for a
/// raw key (ESTATEENCRYPTION_SPEC E-2). The bytes count up from 0x10 so a transposed
/// or truncated key is a different key. It guards a scratch file removed on return and
/// is not an estate key.
const RAW_KEY_HEX: &str = "101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f";

/// A second raw key, differing from `RAW_KEY_HEX` in every byte, used to show that the
/// codec rejects a key that did not write the file.
const WRONG_KEY_HEX: &str = "f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff000102030405060708090a0b0c0d0e0f";

/// The SQLite file-header magic, 16 bytes including the trailing NUL. A plaintext
/// database begins with it; a database the codec encrypted does not.
const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// Process-wide counter, so scratch directories never collide across parallel tests.
static COUNTER: AtomicUsize = AtomicUsize::new(0);

/// A fresh directory under the system temp directory, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    /// Creates an empty directory whose name carries `tag`, this process id and a
    /// counter. A leftover from an earlier run that died before its cleanup is replaced.
    fn new(tag: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!(
            "estate-sqlcipher-engine-{tag}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the scratch directory");
        Scratch(dir)
    }

    /// The path of a file named `name` inside the directory.
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    /// Removes the directory and everything in it. Every connection a test opened
    /// has dropped by now, because `Scratch` is declared before them.
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Runs `sql` on `conn` and returns the first column of the first row as text.
/// A statement that does not answer panics: on the linked engine every query
/// used here must return a row.
fn first_text(conn: &Connection, sql: &str) -> String {
    conn.query_row(sql, [], |row| row.get::<_, String>(0))
        .unwrap_or_else(|e| panic!("`{sql}` must answer on the linked engine: {e}"))
}

/// Opens `path` and keys it with the raw key `key_hex`. The key is a 64-digit hex
/// literal written by this file, so interpolating it into the PRAGMA cannot carry a
/// quote.
fn open_keyed(path: &Path, key_hex: &str) -> Connection {
    let conn = estate_encryption::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open the keyed database file");
    conn.execute_batch(&format!("PRAGMA key = \"x'{key_hex}'\";"))
        .expect("PRAGMA key must be accepted by the linked engine");
    conn
}

#[test]
fn memory_connection_reports_the_vendored_cipher_version() {
    let vendored = sqlcipher::vendored_engine_version();
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open :memory: connection");
    let got = first_text(&conn, "PRAGMA cipher_version");
    assert_eq!(
        got,
        vendored.cipher_version,
        "PRAGMA cipher_version must be the CIPHER_VERSION_NUMBER and CIPHER_VERSION_BUILD of the vendored SQLCipher sqlite3.c"
    );
}

#[test]
fn memory_connection_reports_the_vendored_sqlite_version() {
    let vendored = sqlcipher::vendored_engine_version();
    let conn = estate_encryption::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization succeeds")
        .expect("open :memory: connection");
    let got = first_text(&conn, "SELECT sqlite_version()");
    assert_eq!(
        got,
        vendored.sqlite_version,
        "sqlite_version() must be the SQLITE_VERSION of the vendored SQLCipher include/sqlite3.h"
    );
}

#[test]
fn rusqlite_library_version_is_the_vendored_sqlite_version() {
    let vendored = sqlcipher::vendored_engine_version();
    assert_eq!(
        rusqlite::version(),
        vendored.sqlite_version,
        "rusqlite::version() (sqlite3_libversion) must be the SQLITE_VERSION of the vendored SQLCipher include/sqlite3.h"
    );
}

#[test]
fn rusqlite_version_number_is_the_vendored_number_and_the_floor() {
    let vendored = sqlcipher::vendored_engine_version();
    let linked = rusqlite::version_number();
    assert_eq!(
        linked,
        vendored.sqlite_version_number,
        "rusqlite::version_number() (sqlite3_libversion_number) must be the SQLITE_VERSION_NUMBER of the vendored SQLCipher include/sqlite3.h"
    );
    assert_eq!(
        linked, SQLITE_VERSION_FLOOR,
        "the linked SQLite {linked} must equal estate_encryption::SQLITE_VERSION_FLOOR {SQLITE_VERSION_FLOOR}"
    );
}

#[test]
fn keyed_file_database_is_encrypted_and_reports_the_vendored_versions() {
    let dir = Scratch::new("keyed-file");
    let path = dir.file("estate.sqlite");

    {
        let conn = open_keyed(&path, RAW_KEY_HEX);
        conn.execute_batch(
            "CREATE TABLE probe(id INTEGER PRIMARY KEY, label TEXT NOT NULL); \
             INSERT INTO probe(id, label) VALUES (1, 'engine-identity');",
        )
        .expect("write a row through the keyed connection");
    }

    let file_bytes = std::fs::read(&path).expect("read the database file");
    assert!(
        file_bytes.len() >= SQLITE_MAGIC.len(),
        "the keyed file must hold at least one page, got {} bytes",
        file_bytes.len()
    );
    assert_ne!(
        &file_bytes[..SQLITE_MAGIC.len()],
        SQLITE_MAGIC,
        "a keyed database must not begin with the plaintext SQLite magic: the codec is not encrypting"
    );

    let conn = open_keyed(&path, RAW_KEY_HEX);
    let label: String = conn
        .query_row("SELECT label FROM probe WHERE id = 1", [], |row| row.get(0))
        .expect("the row written under the key must read back under the same key");
    assert_eq!(label, "engine-identity");

    let vendored = sqlcipher::vendored_engine_version();
    let cipher = first_text(&conn, "PRAGMA cipher_version");
    assert_eq!(
        cipher,
        vendored.cipher_version,
        "PRAGMA cipher_version on a keyed file must be the CIPHER_VERSION_NUMBER and CIPHER_VERSION_BUILD of the vendored SQLCipher sqlite3.c"
    );
    let sqlite = first_text(&conn, "SELECT sqlite_version()");
    assert_eq!(
        sqlite,
        vendored.sqlite_version,
        "sqlite_version() on a keyed file must be the SQLITE_VERSION of the vendored SQLCipher include/sqlite3.h"
    );
    drop(conn);

    let wrong = open_keyed(&path, WRONG_KEY_HEX);
    let outcome = wrong.query_row("SELECT count(*) FROM sqlite_master", [], |row| row.get::<_, i64>(0));
    assert!(
        outcome.is_err(),
        "a key that did not write the file must not read it, but the schema query answered {outcome:?}"
    );
}
