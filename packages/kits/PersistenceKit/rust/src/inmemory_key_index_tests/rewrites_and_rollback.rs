// codechi:test zit
//! Key rewrites move the delete match, and a rolled-back key delete leaves the key findable.

use super::scan_comparison::delete_counted;
use super::support::{KV, PAGES, eq, kv_store, numbered, text};
use super::table_fixtures::{page_row, pages_store};
use crate::error::StorageError;
use crate::storage::{IsolationLevel, Storage};
use std::collections::BTreeMap;

// ─────────────────────────────────────────────────────────────────
// Rewritten keys
// ─────────────────────────────────────────────────────────────────

#[test]
fn t3_update_rewriting_a_text_key_moves_the_delete_match() {
    let storage = kv_store(&["a".to_string(), "c".to_string()]);
    let rows = storage.row_store();
    let updated = rows
        .update(
            KV,
            BTreeMap::from([("id".to_string(), text("b"))]),
            &eq(KV, "id", text("a")),
        )
        .expect("update");
    assert_eq!(updated, 1);
    assert_eq!(
        rows.delete(KV, &eq(KV, "id", text("b"))).expect("delete b"),
        1,
        "the rewritten key matches"
    );
    assert_eq!(
        rows.delete(KV, &eq(KV, "id", text("a"))).expect("delete a"),
        0,
        "the old key matches nothing"
    );
    assert_eq!(rows.count(KV, None).expect("count"), 1, "the row keyed c remains");
}

#[test]
fn t3_upsert_hit_rewriting_the_primary_key_moves_the_delete_match() {
    let storage = pages_store();
    let rows = storage.row_store();
    rows.insert(PAGES, page_row("old", "home"))
        .expect("insert page");
    rows.upsert(PAGES, page_row("new", "home"), &["slug".to_string()])
        .expect("upsert page");
    assert_eq!(
        rows.count(PAGES, None).expect("count"),
        1,
        "the upsert hit updates the row in place"
    );
    assert_eq!(
        rows.delete(PAGES, &eq(PAGES, "id", text("old"))).expect("delete old"),
        0,
        "the replaced key matches nothing"
    );
    assert_eq!(
        rows.delete(PAGES, &eq(PAGES, "id", text("new"))).expect("delete new"),
        1,
        "the written key matches"
    );
}

// ─────────────────────────────────────────────────────────────────
// Rollback
// ─────────────────────────────────────────────────────────────────

#[test]
fn t4_rolled_back_key_delete_leaves_the_key_findable() {
    let storage = kv_store(&numbered(8));
    let result = storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        let removed = tx.row_store().delete(KV, &eq(KV, "id", text("k3")))?;
        assert_eq!(removed, 1);
        Err(StorageError::InvalidQuery {
            detail: "roll back after a key delete".to_string(),
        })
    });
    assert!(
        matches!(result, Err(StorageError::InvalidQuery { .. })),
        "the block's error is returned: {result:?}"
    );
    assert_eq!(
        storage
            .row_store()
            .count(KV, Some(&eq(KV, "id", text("k3"))))
            .expect("count"),
        1,
        "the rollback restores k3"
    );

    let (removed, evaluated) = delete_counted(&storage, KV, &eq(KV, "id", text("k3")));
    assert_eq!(removed, 1, "a key delete after the rollback finds the restored row");
    assert_eq!(
        evaluated, 1,
        "and it evaluates its one candidate, not all 8 rows"
    );
}
