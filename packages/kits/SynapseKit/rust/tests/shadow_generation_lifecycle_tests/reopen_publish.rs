// codechi:test zit
//! Begin over an abandoned shadow cleans it; a publish stays visible after reopen.

use super::*;

// ── Re-begin over a stale shadow deletes stale rows ───────────────────────────
//
// Re-begin deletes the stale rows via `abandon_shadow_generation` before allocating
// the new generation, so a reopen sees only serving vectors.
#[test]
fn begin_over_abandoned_shadow_cleans_stale_rows() {
    const MODEL: &str = "b2-rebegin";
    let (_scratch, path) = tmp_db();
    let store = open_store(&path);

    insert_serving(&store, MODEL, 2, 0x4444_0000);

    // First begin: write a shadow vector (simulates crash mid-build).
    store.begin_shadow_generation(&[MODEL]).expect("begin 1");
    store
        .add_vector("stale-item", &Engram::new(0xFFFF, 0, 0, 0), MODEL, "v2", FILED_AT + 1)
        .expect("add stale");

    // Second begin (re-entry) must abandon the first shadow's rows
    // before allocating the new generation.
    store.begin_shadow_generation(&[MODEL]).expect("begin 2 (re-begin)");

    // Abandon the second shadow cleanly.
    store.abandon_shadow_generation(&[MODEL]).expect("abandon 2");

    // Reopen to rebuild resident index from table.
    drop(store);
    let store2 = open_store(&path);

    let results = store2
        .find_nearest(&Engram::new(0xFFFF, 0, 0, 0), MODEL, 10)
        .expect("find_nearest after re-begin + abandon");
    let ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();

    assert!(
        !ids.contains(&"stale-item"),
        "B2 FAILED: stale shadow item from first abandoned build is still on disk \
         after re-begin. begin_shadow_generation must delete stale rows. ids={ids:?}"
    );
}

// ── Reopen: serving rows visible after publish + reopen ─────────────────────
//
// The reopened store derives the serving predicate from the registry, not from an empty cache.
#[test]
fn reopen_serving_generation_visible_after_publish() {
    const MODEL: &str = "reopen-gen-visibility";
    let (_scratch, path) = tmp_db();
    let store = open_store(&path);

    // Write 3 binary rows at serving generation (generation = 0).
    // These become stale (pending-reclaim) after publish.
    for i in 0..3u64 {
        let e = Engram::new(0xAAAA_0000 ^ (i * 0x1111), 0, 0, 0);
        store
            .add_vector(&format!("old-{i}"), &e, MODEL, "v1", FILED_AT)
            .expect("add old serving vector");
    }

    // Open shadow generation. Registry now has serving_generation=0,
    // shadow_generation=1 for MODEL.
    store
        .begin_shadow_generation(&[MODEL])
        .expect("begin shadow");

    // Write 2 binary rows into shadow generation (generation = 1).
    let new0_engram = Engram::new(0xBBBB_0000, 0xCCCC, 0, 0);
    let new1_engram = Engram::new(0xDDDD_0000, 0xEEEE, 0, 0);
    store
        .add_vector("new-0", &new0_engram, MODEL, "v2", FILED_AT + 1)
        .expect("add shadow vector new-0");
    store
        .add_vector("new-1", &new1_engram, MODEL, "v2", FILED_AT + 1)
        .expect("add shadow vector new-1");

    // Publish: registry flips to serving_generation=1. Generation-0 rows are
    // pending-reclaim; generation-1 rows are now the serving set.
    store
        .publish_shadow_generation(&[MODEL])
        .expect("publish shadow");

    // Drop the store: all in-memory caches (serving_generations, etc.) are cleared.
    drop(store);

    // Reopen: the serving_generations cache is empty.
    let store2 = open_store(&path);

    // find_nearest triggers ensure_index_built_locked (index_built = false).
    // The correct predicate must be derived from the registry (serving_gen = 1),
    // not from the empty in-memory cache (which would yield generation = 0).
    let results = store2
        .find_nearest(&new0_engram, MODEL, 10)
        .expect("find_nearest after reopen");
    let ids: Vec<&str> = results.iter().map(|r| r.item_id.as_str()).collect();

    assert!(
        ids.contains(&"new-0"),
        "REOPEN REGRESSION: new-0 was not found after publish + reopen. \
         The resident binary index was built from generation-0 rows (empty cache \
         predicate), not from the generation-1 serving rows in the registry. \
         ids={ids:?}"
    );
}
