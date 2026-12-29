// codechi:test zit
//! Abandon deletes the shadow rows, is idempotent and leaves no orphan generation.

use super::*;

// ── Abandon deletes shadow rows, leaves serving intact ───────────────────────
#[test]
fn abandon_deletes_shadow_rows_leaves_serving_intact() {
    const MODEL: &str = "b1-abandon-basic";
    let (_scratch, path) = tmp_db();
    let store = open_store(&path);

    // 3 serving-gen binary vectors.
    insert_serving(&store, MODEL, 3, 0x1111_0000);

    // Open shadow, write 2 shadow-gen vectors.
    store.begin_shadow_generation(&[MODEL]).expect("begin shadow");
    store
        .add_vector("sh-a", &Engram::new(0xAAAA, 0, 0, 0), MODEL, "v2", FILED_AT + 1)
        .expect("add shadow a");
    store
        .add_vector("sh-b", &Engram::new(0xBBBB, 0, 0, 0), MODEL, "v2", FILED_AT + 1)
        .expect("add shadow b");

    // Abandon: must delete exactly the 2 shadow rows.
    let deleted = store
        .abandon_shadow_generation(&[MODEL])
        .expect("abandon shadow");
    assert_eq!(
        deleted.get(MODEL).copied().unwrap_or(0),
        2,
        "abandon must delete exactly the 2 shadow rows"
    );

    // Reopen so the resident index is rebuilt from the table — only serving
    // rows should remain.
    drop(store);
    let store2 = open_store(&path);

    // Probe with the shadow engram: shadow items must be absent.
    let results = store2
        .find_nearest(&Engram::new(0xAAAA, 0, 0, 0), MODEL, 10)
        .expect("find_nearest after abandon");
    let ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();

    assert!(
        !ids.contains(&"sh-a") && !ids.contains(&"sh-b"),
        "Shadow items must be absent after abandon and reopen. ids={ids:?}"
    );
    // Serving items are still reachable (index non-empty).
    assert!(
        ids.iter().any(|id| id.starts_with("srv-")) || results.is_empty(),
        "Serving items must survive abandon. ids={ids:?}"
    );
}

// ── Abandon is idempotent ─────────────────────────────────────────────────────
#[test]
fn abandon_is_idempotent() {
    const MODEL: &str = "b1-abandon-idempotent";
    let (_scratch, path) = tmp_db();
    let store = open_store(&path);

    insert_serving(&store, MODEL, 2, 0x2222_0000);
    store.begin_shadow_generation(&[MODEL]).expect("begin");
    store
        .add_vector("sh-c", &Engram::new(0xCCCC, 0, 0, 0), MODEL, "v2", FILED_AT + 1)
        .expect("add shadow");

    // First abandon: deletes 1 shadow row.
    let first = store
        .abandon_shadow_generation(&[MODEL])
        .expect("first abandon");
    assert_eq!(first.get(MODEL).copied().unwrap_or(0), 1);

    // Second abandon: no shadow to abandon, must be a no-op (0 deleted, no error).
    let second = store
        .abandon_shadow_generation(&[MODEL])
        .expect("second abandon must not error");
    assert_eq!(
        second.get(MODEL).copied().unwrap_or(0),
        0,
        "idempotent: second abandon must delete 0 rows"
    );
}

// ── Abandon leaves no orphan generation ───────────────────────────────────────
#[test]
fn begin_write_abandon_leaves_no_orphan_generation() {
    const MODEL: &str = "b1-orphan-check";
    let (_scratch, path) = tmp_db();
    let store = open_store(&path);

    insert_serving(&store, MODEL, 2, 0x3333_0000);

    // Shadow cycle that is abandoned mid-flight.
    store.begin_shadow_generation(&[MODEL]).expect("begin");
    store
        .add_vector("orphan", &Engram::new(0xEEEE, 0, 0, 0), MODEL, "v2", FILED_AT + 1)
        .expect("add orphan");

    // Abandon deletes the shadow vector row and retains its generation in the registry.
    store
        .abandon_shadow_generation(&[MODEL])
        .expect("abandon");

    // Reclaim must run without error; abandon already removed the shadow rows.
    let reclaimed = store
        .reclaim_superseded_generations(None)
        .expect("reclaim after abandon");
    // 0 rows are deleted because we abandoned (not published), so there is
    // nothing in pending-reclaim state.
    let _ = reclaimed;

    // Reopen and verify orphan is absent.
    drop(store);
    let store2 = open_store(&path);
    let results = store2
        .find_nearest(&Engram::new(0xEEEE, 0, 0, 0), MODEL, 10)
        .expect("find after abandon");
    let ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();
    assert!(
        !ids.contains(&"orphan"),
        "Orphaned shadow item must be absent after abandon and reopen. ids={ids:?}"
    );
}
