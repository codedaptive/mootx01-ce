// codechi:test zit
//! `SqliteShard`: the shard writer, its keying and its file mode.

use persistence_kit::{ensure_install_key, SqliteShard, Storage, StorageError, TypedValue};
use std::path::Path;

use super::support::*;

// ─── SqliteShard: the shard writer ──────────────────────────────────────────

/// `create` claims the path exclusively: an existing file is refused, never
/// reused or replaced, and is left as it was.
#[test]
fn shard_create_refuses_an_existing_file() {
    let dir = TempDir::new("shard-exclusive");
    let path = dir.file("estate.shard.sqlite");
    std::fs::write(&path, b"someone else's shard").unwrap();
    let estate = sqlite_at(&dir.file("estate.sqlite"));
    assert!(SqliteShard::create(&path, estate.configuration()).is_err(), "an existing file must be refused");
    assert_eq!(std::fs::read(&path).unwrap(), b"someone else's shard", "the existing file is untouched");
}

/// A shard written for an estate opened with an explicit FullDatabase key,
/// and no `db.key` beside it, is keyed with that key and merges. A writer
/// keyed from a sibling key file would write a shard the merge cannot read.
#[test]
fn shard_keyed_with_the_explicit_estate_key_merges() {
    let dir = TempDir::new("shard-explicit");
    let key: Vec<u8> = (0u8..32).map(|b| b.wrapping_mul(11).wrapping_add(5)).collect();
    let estate = keyed_estate(&dir.file("estate.sqlite"), &key);
    let path = dir.file("estate.shard.sqlite");
    let shard = SqliteShard::create(&path, estate.configuration()).expect("create shard");
    shard.exec(SHARD_DDL).unwrap();
    shard
        .insert(
            "items",
            &["id", "val"],
            &[
                vec![TypedValue::Text("a".into()), TypedValue::Text("one".into())],
                vec![TypedValue::Text("b".into()), TypedValue::Text("two".into())],
            ],
        )
        .unwrap();
    shard.close().unwrap();
    assert!(!is_plaintext_sqlite(Path::new(&path)), "the shard is encrypted under the estate's key");

    estate.merge_shard(&path, &[COPY_ITEMS.to_string()]).expect("merge the shard");
    assert_eq!(val(&estate, "a").as_deref(), Some("one"));
    assert_eq!(val(&estate, "b").as_deref(), Some("two"));
    SqliteShard::remove_file(&path);
    assert!(!Path::new(&path).exists(), "remove_file deletes the shard");
}

/// An estate that adopted the install `db.key` at open hands that key to the
/// shard through its configuration (the sibling `db.key` is the Rust install-key source).
#[test]
fn shard_keyed_with_the_adopted_install_key_merges() {
    let dir = TempDir::new("shard-install");
    ensure_install_key(&dir.0, &key_backup(&dir.0)).expect("install key");
    let estate = sqlite_at(&dir.file("estate.sqlite"));
    let path = dir.file("estate.shard.sqlite");
    let shard = SqliteShard::create(&path, estate.configuration()).expect("create shard");
    shard.exec(SHARD_DDL).unwrap();
    shard.insert("items", &["id", "val"], &[vec![TypedValue::Text("k".into()), TypedValue::Text("install".into())]]).unwrap();
    shard.close().unwrap();
    assert!(!is_plaintext_sqlite(Path::new(&path)));
    estate.merge_shard(&path, &[COPY_ITEMS.to_string()]).expect("merge the shard");
    assert_eq!(val(&estate, "k").as_deref(), Some("install"));
}

/// `insert` validates the table and column names before they reach SQL.
#[test]
fn shard_insert_rejects_an_unsafe_identifier() {
    let dir = TempDir::new("shard-ident");
    let estate = sqlite_at(&dir.file("estate.sqlite"));
    let shard = SqliteShard::create(&dir.file("estate.shard.sqlite"), estate.configuration()).unwrap();
    shard.exec(SHARD_DDL).unwrap();
    let row = vec![TypedValue::Text("x".into())];
    assert!(matches!(
        shard.insert("items\"; DROP TABLE items; --", &["id"], std::slice::from_ref(&row)),
        Err(StorageError::InvalidIdentifier { .. })
    ));
    assert!(matches!(shard.insert("items", &["id\" OR 1"], &[row]), Err(StorageError::InvalidIdentifier { .. })));
    shard.close().unwrap();
}

/// A new shard file is owner-only (0600), as a new estate file is: a
/// plaintext estate's shard holds user content until the merge removes it.
/// The shard is in WAL mode: a write leaves a `-wal` sidecar
/// until close.
#[cfg(unix)]
#[test]
fn shard_file_is_owner_only() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = TempDir::new("shard-mode");
    let estate = sqlite_at(&dir.file("estate.sqlite"));
    let path = dir.file("estate.shard.sqlite");
    let shard = SqliteShard::create(&path, estate.configuration()).unwrap();
    shard.exec(SHARD_DDL).unwrap();
    assert!(Path::new(&format!("{path}-wal")).exists(), "the shard is in WAL mode");
    shard.close().unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
}
