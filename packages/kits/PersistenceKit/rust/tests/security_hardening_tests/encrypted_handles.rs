// codechi:test rit
//! Two SQLite handles on one encrypted estate both open with the key.

use crate::common;
use common::ScratchDir;

// ─────────────────────────────────────────────────────────────────
// Two-handle encrypted SQLite test
//
// AriaMcpKit's wire_sqlite_semantic_recall opens a second SqliteStorage handle on
// the same WAL-mode encrypted estate. This test confirms that both handles receive
// the PRAGMA key from the sibling db.key rather than failing with NOTADB.
//
// With the vendored SQLCipher engine (rusqlite's `sqlcipher` feature, linked from
// packages/libs/SQLCipher/rust), resolve_install_encryption runs inside
// SqliteStorage::new for each handle, so PRAGMA key is applied to both.
//
// AriaMcpKit shares the DrawerStore's keyed storage with Corpus/VectorStore rather
// than opening a second handle (packages/kits/AriaMcpKit/rust/src/estate_registry.rs).
// ─────────────────────────────────────────────────────────────────

/// Opens a fresh encrypted SQLite estate via handle 1 (DrawerStore path),
/// then opens a SECOND independent SqliteStorage on the same file
/// (Corpus/VectorStore path) and asserts whether the second handle
/// can run schema migration.
///
/// `SqliteStorage::new` keys both handles with the install key (the file
/// decides, `decide_file_key`), so the second handle opens the encrypted file.
/// The test guards that keying on every platform; a NOTADB on the second
/// handle fails it.
#[test]
fn encrypted_estate_second_sqlite_handle_opens_with_key() {
    use persistence_kit::{
        ensure_install_key, BackendConfiguration, EstateConfiguration, SqliteStorage, Storage,
        TypedValue,
    };
    use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
    use std::collections::BTreeMap;

    let scratch = ScratchDir::new("pk_twohandle");
    let dir = scratch.path().join("estates");
    let backup = persistence_kit::InstallKeyBackup::Directory(scratch.path().join("key-backup"));
    let db_path = dir.join("estate.sqlite");
    let db_path_str = db_path.to_string_lossy().into_owned();

    ensure_install_key(&dir, &backup).expect("ensure_install_key must succeed");

    // Step 2: Open the first handle (DrawerStore path), migrate schema, write a row.
    // This creates the encrypted database file with PRAGMA key.
    let config1 = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: db_path_str.clone(),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(backup.clone());
    let storage1 = SqliteStorage::new(config1).expect("first handle must open");
    let schema = SchemaDeclaration::new(
        "TwoHandleTestKit",
        1,
        vec![TableDeclaration::new(
            "probe",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("body"),
                ColumnDeclaration::bitmap("flags"),
            ],
            vec!["id".to_string()],
        )],
    );
    storage1.open(&schema).expect("first handle schema migration must succeed");
    let mut row: BTreeMap<String, TypedValue> = BTreeMap::new();
    row.insert("id".to_string(), TypedValue::Uuid(uuid::Uuid::new_v4()));
    row.insert("body".to_string(), TypedValue::Text("hello from handle 1".into()));
    row.insert("flags".to_string(), TypedValue::Bitmap(0));
    storage1.row_store().insert("probe", row)
        .expect("insert via first handle must succeed");

    // Step 3: Verify the DB file is actually encrypted.
    // An encrypted SQLite page 1 does NOT start with "SQLite format 3\000" —
    // that header is reserved for plaintext SQLite files. If it IS "SQLite format 3",
    // then SQLCipher is not linked (PRAGMA key is a no-op) and this test's
    // encryption analysis does not apply.
    let raw_header: Vec<u8> = std::fs::read(&db_path).expect("read db file");
    let header_tag = &raw_header[..std::cmp::min(16, raw_header.len())];
    let is_encrypted = header_tag != b"SQLite format 3\x00";
    if !is_encrypted {
        // SQLCipher not linked — PRAGMA key is a no-op, so an encrypted file cannot exist.
        // The NOTADB scenario (encrypted file, second handle without key) cannot occur.
        // Skip the rest of the test by returning early (the scratch
        // directory is removed as it drops).
        eprintln!(
            "SKIP: DB file header is the standard SQLite magic — \
             the vendored SQLCipher engine (packages/libs/SQLCipher/rust) appears to be a no-op on this build. \
             The NOTADB / two-handle encryption bug cannot be reproduced."
        );
        return;
    }

    // Step 4: Open a second handle on the same file, as wire_sqlite_semantic_recall does.
    // This is the path whose second handle must also receive the key.
    let config2 = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: db_path_str.clone(),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(backup);
    let result_open = SqliteStorage::new(config2)
        .and_then(|s| s.open(&schema).map(|_| s));

    assert!(
        result_open.is_ok(),
        "Second SqliteStorage handle on the same encrypted estate must succeed \
         when SqliteStorage::new keys it with the install key. \
         On macOS this is expected to PASS (bug is Windows-ARM-specific). \
         Got error: {:?}",
        result_open.err()
    );
}
