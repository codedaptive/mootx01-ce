// codechi:test zit
//! Reclaim keeps every building shadow, from this process and a prior one.

use super::*;

// ── Reclaim protects every 'building' shadow; abandon ends one ────────────────
//
// STRATEGY:
//   Write a 'building' shadow for PRIOR_MODEL, then drop the store to simulate
//   a crash. Reopen and begin a shadow for OPEN_MODEL in the new instance.
//   Reclaim keeps both shadows: the registry state, not the opening instance,
//   makes a shadow active. An explicit abandon of PRIOR_MODEL then
//   deletes its shadow rows, and a later reclaim leaves none behind.
#[test]
fn reclaim_protects_building_shadows_from_prior_and_current_process() {
    const OPEN_MODEL: &str = "b3-open";
    const PRIOR_MODEL: &str = "b3-prior";
    let (_scratch, path) = tmp_db();
    let (store, storage) = open_store_with_storage(&path);

    // Serving vectors for both models.
    insert_serving(&store, OPEN_MODEL, 2, 0x5555_0000);
    insert_serving(&store, PRIOR_MODEL, 2, 0x6666_0000);

    // Open a shadow for PRIOR_MODEL and write one shadow vector.
    store
        .begin_shadow_generation(&[PRIOR_MODEL])
        .expect("begin prior-process shadow");
    store
        .add_vector(
            "prior-shadow-item",
            &Engram::new(0x6B6B, 0, 0, 0),
            PRIOR_MODEL,
            "v2",
            FILED_AT + 1,
        )
        .expect("add prior-process shadow item");

    // Drop the store to simulate a crash. PRIOR_MODEL stays 'building' in the
    // registry.
    drop(store);
    drop(storage);

    let (store, storage) = open_store_with_storage(&path);

    // Open a shadow for OPEN_MODEL in the new instance.
    store
        .begin_shadow_generation(&[OPEN_MODEL])
        .expect("begin open model shadow");
    store
        .add_vector(
            "open-shadow-item",
            &Engram::new(0x5A5A, 0, 0, 0),
            OPEN_MODEL,
            "v2",
            FILED_AT + 2,
        )
        .expect("add open shadow item");

    let reclaimed = store
        .reclaim_superseded_generations(None)
        .expect("reclaim");

    let mut problems = Vec::new();
    for model in [PRIOR_MODEL, OPEN_MODEL] {
        if let Some(n) = reclaimed.get(model) {
            problems.push(format!("reclaim deleted {n} rows for {model}; it must delete none"));
        }
        if registry_shadow(&storage, model) != Some((1, "building".to_string())) {
            problems.push(format!(
                "registry for {model} must still record building shadow 1 after reclaim; got {:?}",
                registry_shadow(&storage, model)
            ));
        }
    }
    let prior_raw = raw_generations_for_item(&storage, PRIOR_MODEL, "prior-shadow-item");
    if prior_raw != vec![1] {
        problems.push(format!(
            "prior-shadow-item must survive reclaim at generation 1; raw generations={prior_raw:?}"
        ));
    }
    let open_raw = raw_generations_for_item(&storage, OPEN_MODEL, "open-shadow-item");
    if open_raw != vec![1] {
        problems.push(format!(
            "open-shadow-item must survive reclaim at generation 1; raw generations={open_raw:?}"
        ));
    }
    assert!(
        problems.is_empty(),
        "RECLAIM SHADOW GUARD REGRESSION: reclaim deleted a building shadow.\n  {}",
        problems.join("\n  ")
    );

    // The explicit abandon ends PRIOR_MODEL's shadow; reclaim then finds no
    // row at that generation.
    let abandoned = store
        .abandon_shadow_generation(&[PRIOR_MODEL])
        .expect("abandon prior-process shadow");
    assert_eq!(abandoned.get(PRIOR_MODEL).copied(), Some(1));
    store
        .reclaim_superseded_generations(None)
        .expect("reclaim after abandon");
    assert!(
        raw_generations_for_item(&storage, PRIOR_MODEL, "prior-shadow-item").is_empty(),
        "no prior-shadow-item row may remain after abandon and reclaim"
    );
    assert_eq!(
        raw_generation_stats(&storage, PRIOR_MODEL),
        (1, 2),
        "PRIOR_MODEL must hold exactly its two serving rows at one generation"
    );
    assert_eq!(
        raw_generations_for_item(&storage, OPEN_MODEL, "open-shadow-item"),
        vec![1],
        "abandoning PRIOR_MODEL must not touch OPEN_MODEL's shadow"
    );
}
