// codechi:test zit
//! `Storage::merge_shard`: the copy, its rollback, and the caller's own transaction.

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    ensure_install_key, BackendConfiguration, EstateConfiguration, EstateEncryptionConfig,
    IsolationLevel, SqliteStorage, Storage, StorageError,
};
use std::path::Path;
use uuid::Uuid;

use super::support::*;

// ─── Backends without the merge ─────────────────────────────────────────────

/// The trait default refuses: InMemory has no file to attach.
#[test]
fn inmemory_merge_shard_is_feature_gated() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.open(&schema()).unwrap();
    match storage.merge_shard("/nonexistent/shard.sqlite", &[COPY_ITEMS.to_string()]) {
        Err(StorageError::FeatureGated { feature }) => assert_eq!(feature, "mergeShard"),
        other => panic!("expected FeatureGated mergeShard, got {other:?}"),
    }
}

// ─── SQLite: the copy ───────────────────────────────────────────────────────

/// A plaintext estate attaches the shard `KEY ''`, copies its rows, and
/// detaches it: a second merge can attach `shard` again.
#[test]
fn plaintext_merge_copies_rows_and_detaches() {
    let dir = TempDir::new("plain");
    let estate = sqlite_at(&dir.file("estate.sqlite"));
    estate.row_store().insert("items", row("a", "estate")).unwrap();
    let (s1, s2) = (dir.file("estate.shard-1.sqlite"), dir.file("estate.shard-2.sqlite"));
    write_shard(&s1, &[("b", "shard-1"), ("c", "shard-1")]);
    write_shard(&s2, &[("c", "shard-2"), ("d", "shard-2")]);

    estate.merge_shard(&s1, &[COPY_ITEMS.to_string()]).expect("first merge");
    estate.merge_shard(&s2, &[COPY_ITEMS.to_string()]).expect("second merge: the first one detached");

    assert_eq!(val(&estate, "a").as_deref(), Some("estate"));
    assert_eq!(val(&estate, "b").as_deref(), Some("shard-1"));
    assert_eq!(val(&estate, "c").as_deref(), Some("shard-2"), "OR REPLACE: the later shard wins");
    assert_eq!(val(&estate, "d").as_deref(), Some("shard-2"));
    assert_eq!(count_items(&estate), 4);
}

/// A plaintext estate attaches the shard `KEY ''`; with no copy statements
/// the attach/detach bracket alone succeeds, and a second empty merge proves
/// the first detached the shard.
#[test]
fn merge_shard_plaintext_branch_uses_key_empty_string() {
    let dir = TempDir::new("empty");
    let estate = sqlite_at(&dir.file("estate.sqlite"));
    let shard = dir.file("estate.shard.sqlite");
    write_shard(&shard, &[("x", "shard")]);
    estate.merge_shard(&shard, &[]).expect("empty merge");
    // A shard left attached would make this ATTACH fail.
    estate.merge_shard(&shard, &[]).expect("second empty merge: the first detached the shard");
    assert_eq!(count_items(&estate), 0, "no copy statements, nothing merged");
}

/// A failing copy statement rolls the whole merge back, the shard is still
/// detached, and the estate stays writable.
#[test]
fn failing_copy_rolls_back_and_detaches() {
    let dir = TempDir::new("fail");
    let estate = sqlite_at(&dir.file("estate.sqlite"));
    let shard = dir.file("estate.shard.sqlite");
    write_shard(&shard, &[("b", "shard")]);

    let result = estate.merge_shard(
        &shard,
        &[COPY_ITEMS.to_string(), "INSERT INTO no_such_table SELECT * FROM shard.items".to_string()],
    );
    assert!(result.is_err(), "the second statement must fail the merge");
    assert_eq!(val(&estate, "b"), None, "the first statement's rows must be rolled back");

    estate.row_store().insert("items", row("after", "estate")).expect("estate writable after a failed merge");
    estate.merge_shard(&shard, &[COPY_ITEMS.to_string()]).expect("shard was detached after the failure");
    assert_eq!(val(&estate, "b").as_deref(), Some("shard"));
}

/// A missing shard file is not created as an empty attachment silently
/// merged: the copy reads `shard.items`, which does not exist, so it fails.
#[test]
fn missing_shard_fails() {
    let dir = TempDir::new("missing");
    let estate = sqlite_at(&dir.file("estate.sqlite"));
    let result = estate.merge_shard(&dir.file("absent.sqlite"), &[COPY_ITEMS.to_string()]);
    assert!(result.is_err(), "copying from a shard with no items table must fail");
    estate.row_store().insert("items", row("after", "estate")).expect("estate writable");
}

/// An estate under the install key (a sibling `db.key`) attaches the shard
/// with the same key: the shard, keyed by the same sibling file, decrypts.
#[test]
fn install_keyed_merge_decrypts_the_shard() {
    let dir = TempDir::new("keyed");
    ensure_install_key(&dir.0, &key_backup(&dir.0)).expect("install key");
    let estate = sqlite_at(&dir.file("estate.sqlite"));
    let shard = dir.file("estate.shard.sqlite");
    write_shard(&shard, &[("k", "keyed")]);
    assert!(!is_plaintext_sqlite(Path::new(&shard)), "the shard must be encrypted under the install key");

    estate.merge_shard(&shard, &[COPY_ITEMS.to_string()]).expect("keyed merge");
    assert_eq!(val(&estate, "k").as_deref(), Some("keyed"));
}

/// An estate opened with an explicit FullDatabase key and no `db.key` beside
/// it keys the shard with that same key: the key comes from the estate's own
/// configuration, not from a sibling key file (there is none, so
/// a sibling lookup would attach `KEY ''` and fail on the encrypted shard).
#[test]
fn explicit_key_merge_uses_the_estate_configuration_key() {
    let dir = TempDir::new("explicit-key");
    let key: Vec<u8> = (0u8..32).map(|b| b.wrapping_mul(7).wrapping_add(3)).collect();
    let keyed = |path: &str| {
        let mut config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
        );
        config.encryption_config = EstateEncryptionConfig::full_database_with_key(key.clone());
        let storage = SqliteStorage::new(config).expect("open keyed sqlite storage");
        storage.open(&schema()).expect("open schema");
        storage
    };
    assert!(!dir.0.join("db.key").exists(), "no sibling key file in this case");
    let shard_path = dir.file("estate.shard.sqlite");
    let shard = keyed(&shard_path);
    shard.row_store().insert("items", row("e", "explicit")).unwrap();
    shard.close().unwrap();
    assert!(!is_plaintext_sqlite(Path::new(&shard_path)), "the shard must be encrypted under the explicit key");

    let estate = keyed(&dir.file("estate.sqlite"));
    estate.merge_shard(&shard_path, &[COPY_ITEMS.to_string()]).expect("explicit-key merge");
    assert_eq!(val(&estate, "e").as_deref(), Some("explicit"));
}

// ─── SQLite: the caller's own transaction ───────────────────────────────────

/// Inside the caller's own transaction the merge is refused (it opens its own
/// BEGIN IMMEDIATE, and a shard attached inside the open transaction could
/// not be detached), and the transaction itself is unharmed: its earlier
/// write still commits, and the shard was never attached, so the merge after
/// the transaction succeeds.
#[test]
fn merge_inside_own_transaction_is_refused_and_leaves_no_shard_attached() {
    let dir = TempDir::new("own-tx");
    let estate = sqlite_at(&dir.file("estate.sqlite"));
    let shard = dir.file("estate.shard.sqlite");
    write_shard(&shard, &[("s", "shard")]);

    let mut refusal = None;
    estate
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.row_store().insert("items", row("t", "txn"))?;
            refusal = Some(estate.merge_shard(&shard, &[COPY_ITEMS.to_string()]));
            Ok(())
        })
        .expect("the transaction commits");
    assert!(refusal.unwrap().is_err(), "merge_shard inside a transaction must fail");
    assert_eq!(val(&estate, "t").as_deref(), Some("txn"), "the transaction's own write committed");
    assert_eq!(val(&estate, "s"), None, "nothing was merged");
    estate.merge_shard(&shard, &[COPY_ITEMS.to_string()]).expect("merge after the transaction");
    assert_eq!(val(&estate, "s").as_deref(), Some("shard"));
}
