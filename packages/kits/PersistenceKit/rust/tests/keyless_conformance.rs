// codechi:test rit
// keyless_conformance.rs
//
// Conformance suite pinning "SQLCipher keyless == stock SQLite" behaviour.
// These tests serve as the acceptance gate for any future SQLCipher vendor bump.
//
// A keyless open must produce a standard SQLite file (magic + zero reserve bytes),
// ATTACH with KEY '' must succeed, VACUUM must succeed, and attach_with_install_key
// must use KEY '' when no sibling key file is present.
//
// Background: sqlite3.c:131181 (attachFunc) fires sqlcipherCodecAttach when the
// SQLITE_NULL branch detects reserve>0 on the main database — this causes a
// plaintext ATTACH to fail on any host where the main database has reserve bytes.
// KEY '' sidesteps this: the SQLITE_TEXT/BLOB branch skips codec attachment when
// nKey=0 (sqlite3.c:131171: `if(nKey && zKey)`), regardless of reserve geometry.

use persistence_kit::attach_with_install_key;

use crate::common;

use common::{ScratchDir, Scratched};

/// A database path in a scratch directory of its own, removed when the
/// returned guard drops (pass or fail).
fn temp_path(tag: &str) -> Scratched<std::path::PathBuf> {
    let dir = ScratchDir::new(&format!("pk_kls_{tag}"));
    Scratched::new(dir.path().join("estate.sqlite"), dir)
}

/// A keyless SQLCipher database must be byte-compatible with stock SQLite:
/// header magic "SQLite format 3\0" at bytes 0–15, and reserve-per-page = 0
/// at byte 20 (SQLCipher only sets reserve > 0 on encrypted databases for
/// per-page IV+HMAC overhead).
#[test]
fn keyless_db_header_magic_and_reserve_zero() {
    let path = temp_path("magic");
    // Open and close a keyless connection — no PRAGMA key, no encryption config.
    {
        let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed").expect("open keyless db");
        conn.execute_batch("CREATE TABLE sentinel (id TEXT PRIMARY KEY)")
            .expect("create sentinel table");
        // Connection drops here, closing and flushing to disk.
    }

    let data = std::fs::read(&path).expect("read db file");
    assert!(data.len() >= 21, "db file must be at least 21 bytes (got {})", data.len());

    // SQLite file-format §1.2: bytes 0–15 are the magic header string.
    let magic: &[u8] = b"SQLite format 3\0";
    assert_eq!(
        &data[0..16],
        magic,
        "first 16 bytes must be the SQLite magic header (keyless SQLCipher must be stock-compatible)"
    );

    // SQLite file-format §1.2: byte 20 is reserved space per page.
    // SQLCipher uses reserve > 0 only for encrypted databases; keyless must be 0.
    assert_eq!(
        data[20], 0,
        "reserve bytes per page must be 0 for a keyless SQLCipher database (found {})",
        data[20]
    );
}

/// ATTACH with explicit KEY '' must succeed against a plain (keyless) SQLite
/// database. This pins the safe path through the attachFunc SQLITE_TEXT/BLOB
/// branch (sqlite3.c:131171) where nKey=0 causes sqlcipherCodecAttach to be
/// skipped entirely, regardless of the main database's reserve geometry.
#[test]
fn keyless_attach_key_empty_string_succeeds() {
    let shard_path = temp_path("attach_shard");
    let main_path = temp_path("attach_main");

    // Create the shard with a table via a temporary connection.
    {
        let conn = persistence_kit::sqlite_open_v2(&shard_path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed").expect("open shard db");
        conn.execute_batch("CREATE TABLE items (id TEXT PRIMARY KEY, label TEXT NOT NULL)")
            .expect("create shard table");
    }

    // Open main connection and ATTACH the shard with KEY ''.
    // The SQL matches what encryption/attach_with_install_key.rs:80 emits on the no-key-file branch.
    let conn = persistence_kit::sqlite_open_v2(&main_path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("open main db");
    let attach_sql = format!("ATTACH DATABASE '{}' AS shard KEY ''", shard_path.display());
    conn.execute_batch(&attach_sql)
        .expect("ATTACH KEY '' must succeed on a keyless database");

    // Verify the attached table is accessible through the attached schema.
    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM shard.items", [], |r| r.get(0))
        .expect("SELECT through attached shard must succeed");
    // Table is empty but visible — count=0 proves the schema is accessible.
    assert_eq!(n, 0, "attached shard table must be accessible (count must be 0 for empty table)");
}

/// VACUUM on a keyless SQLCipher database must succeed. VACUUM rebuilds the
/// database file in place; it would fail if the codec tried to decrypt pages
/// that were never encrypted.
#[test]
fn keyless_vacuum_succeeds() {
    let path = temp_path("vacuum");

    // Create a database with data, then delete to give VACUUM something to reclaim.
    {
        let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed").expect("open db for vacuum");
        conn.execute_batch(
            "CREATE TABLE t (x TEXT); INSERT INTO t VALUES ('a'); DELETE FROM t",
        )
        .expect("create + populate + delete");
    }

    // Reopen and run VACUUM on the keyless database.
    let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("reopen db for vacuum");
    conn.execute_batch("VACUUM")
        .expect("VACUUM must succeed on a keyless SQLCipher database");
}

/// attach_with_install_key on a plaintext shard with no sibling key file
/// attaches `KEY ''` and succeeds: an ATTACH with no KEY clause would take
/// SQLCipher's codec-attach path and fail on a keyless shard.
#[test]
fn attach_with_install_key_no_key_file_uses_key_empty_string() {
    // A subdirectory of its own for the shard, holding no key file: the key
    // decision looks beside the shard (shard_path.parent / INSTALL_KEY_FILE).
    let shard_dir = ScratchDir::new("pk_kls_pin");
    let shard_path = shard_dir.path().join("shard.sqlite");
    let main_path = temp_path("pin_main");

    // Create a keyless shard (no sibling db.key file in shard_dir).
    {
        let conn = persistence_kit::sqlite_open_v2(&shard_path, rusqlite::OpenFlags::default())
            .expect("SQLite initialization must succeed").expect("open shard");
        conn.execute_batch("CREATE TABLE items (id TEXT PRIMARY KEY)")
            .expect("create shard table");
    }

    let main_conn = persistence_kit::sqlite_open_v2(&main_path, rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("open main connection");

    // attach_with_install_key must select KEY '' for a plaintext shard: the
    // decision is Plaintext, so no key is loaded and the backup location
    // (inside the scratch directory) is never touched.
    let backup = persistence_kit::InstallKeyBackup::Directory(shard_dir.path().join("key-backup"));
    let result = attach_with_install_key(
        &main_conn,
        shard_path.to_str().expect("shard path must be valid UTF-8"),
        "shard",
        &backup,
    );
    assert!(
        result.is_ok(),
        "attach_with_install_key must succeed when no install key file is present; got {:?}",
        result
    );

    // Verify the attached shard is accessible — the ATTACH succeeded and the
    // schema is visible.
    let n: i64 = main_conn
        .query_row("SELECT COUNT(*) FROM shard.items", [], |r| r.get(0))
        .expect("SELECT through attached shard must succeed");
    assert_eq!(n, 0);
}
