// codechi:test rit
//! V6 to V8 and V11: shard create, merge and attach with an absent shard or estate beside its aside.

use crate::common;
use common::ScratchDir;
use persistence_kit::{
    attach_with_install_key, EstateEncryptionConfig, SqliteShard, Storage, TypedValue,
};

use super::support::*;
use super::support_asserts::*;

/// V6. The shard is absent and its aside is present. `SqliteShard::create` refuses
/// before it claims the name with `O_EXCL`, so no shard file is written and the
/// directory keeps only the aside.
#[test]
fn v6_shard_create_orphan_refuses() {
    let scratch = ScratchDir::new("pk_orphan_v6");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let shard = dir.join(SHARD_NAME);
    let aside = plant_aside(&dir, SHARD_ASIDE_NAME);
    let expected = guard_text(&shard);
    let configuration = config(&dir.join(ESTATE_NAME), &backup, EstateEncryptionConfig::plaintext());

    let err = match SqliteShard::create(&shard.to_string_lossy(), &configuration) {
        Ok(_) => panic!("SqliteShard::create must refuse an orphaned shard path, but it created {shard:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "SqliteShard::create");
    assert_absent(&shard);
    assert_listing(&dir, &[SHARD_ASIDE_NAME]);
}

/// V7. An open estate is asked to merge a shard whose path is absent and whose
/// aside is present. `merge_shard` refuses before its ATTACH, because SQLite
/// creates the file on ATTACH when it is absent. The merge writes no shard file or
/// sidecar, so the only `shard.sqlite*` entry left is the aside.
#[test]
fn v7_merge_shard_orphan_refuses() {
    let scratch = ScratchDir::new("pk_orphan_v7");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let storage = open_plaintext_estate(&dir, &backup);
    let shard = dir.join(SHARD_NAME);
    let aside = plant_aside(&dir, SHARD_ASIDE_NAME);
    let expected = guard_text(&shard);

    let err = match storage.merge_shard(&shard.to_string_lossy(), &[]) {
        Ok(()) => panic!("merge_shard must refuse an orphaned shard path, but it attached and created {shard:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "Storage::merge_shard");
    assert_absent(&shard);
    let shard_entries: Vec<String> =
        listing(&dir).into_iter().filter(|name| name.starts_with(SHARD_NAME)).collect();
    assert_eq!(
        shard_entries,
        vec![SHARD_ASIDE_NAME.to_string()],
        "the refused merge must leave no shard file or sidecar"
    );
}

/// V8. Control. With no aside and no shard, an ordinary shard create, fill, close
/// and merge succeed, and the merged row reads back from the estate. The guard
/// must not refuse the normal path.
#[test]
fn v8_control_shard_create_and_merge_succeed() {
    let scratch = ScratchDir::new("pk_orphan_v8");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let storage = open_plaintext_estate(&dir, &backup);
    let shard_path = dir.join(SHARD_NAME);
    estate_encryption::check_pre_encryption_orphan(&shard_path)
        .expect("precondition: no orphan for the shard path");

    // The shard takes the estate's configuration, as a bulk import does, so it is
    // keyed the way the merge attaches it.
    let shard = SqliteShard::create(&shard_path.to_string_lossy(), storage.configuration())
        .expect("an absent shard with no aside is created");
    shard
        .exec("CREATE TABLE items (id TEXT NOT NULL PRIMARY KEY, val TEXT NOT NULL)")
        .expect("shard DDL");
    shard
        .insert(
            "items",
            &["id", "val"],
            &[vec![TypedValue::Text("s1".into()), TypedValue::Text("from shard".into())]],
        )
        .expect("shard insert");
    shard.close().expect("close the shard before the merge");

    storage
        .merge_shard(&shard_path.to_string_lossy(), &[COPY_ITEMS.to_string()])
        .expect("the shard merges into the estate");
    assert_eq!(val(&storage, "s1").as_deref(), Some("from shard"), "the merged row reads back from the estate");
}

/// V11. The raw-connection ATTACH on an orphaned estate path. `attach_with_install_key`
/// reaches the same decision as an open (the file decides the key), so it refuses
/// with the guard text and attaches nothing: the estate path is not created.
#[test]
fn v11_attach_with_install_key_orphan_refuses() {
    let scratch = ScratchDir::new("pk_orphan_v11");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let estate = dir.join(ESTATE_NAME);
    let aside = plant_aside(&dir, ESTATE_ASIDE_NAME);
    let expected = guard_text(&estate);
    let main = persistence_kit::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("SQLite initialization must succeed").expect("in-memory main connection");

    let err = match attach_with_install_key(&main, &estate.to_string_lossy(), "k", &backup) {
        Ok(()) => panic!("attach_with_install_key must refuse an orphaned estate path, but it attached and created {estate:?}"),
        Err(e) => e.to_string(),
    };
    assert_guard_refusal(&err, &expected, &aside, "attach_with_install_key");
    assert_absent(&estate);
    assert_listing(&dir, &[ESTATE_ASIDE_NAME]);
}
