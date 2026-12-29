// codechi:test rit
use super::*;

// ── T1: engine resume ──────────────────────────────────────────────────────

/// T1. A reindex that completes after the reopen resumes the orphan it finds.
/// It publishes the orphan's generation G (serving G, not G + 1) and ends the
/// building shadow. The ghost row is not served, and every document is served
/// at G.
#[test]
fn t1_completed_reindex_resumes_the_orphan_and_publishes_its_generation() {
    let stopped = stopped_process_with_orphan(RI_MODEL_ID, true);
    assert_eq!(
        stopped.orphan, 2,
        "setup: the orphan is at the serving generation + 1"
    );

    let storage = open_storage(&stopped.config);
    let engine = make_ri_engine(Arc::clone(&storage), &stopped.source);
    engine.reindex(NOW_MILLIS).expect("reindex after the reopen completes");

    let building = engine
        .shared_vector_store()
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(RI_MODEL_ID),
        "B-30: a completed reindex ends the building shadow of every model it owns; \
         building = {building:?}"
    );
    assert_eq!(
        serving_generation(storage.as_ref(), RI_MODEL_ID),
        Some(stopped.orphan),
        "B-30: a completed reindex that found the orphan at G publishes G, not G + 1"
    );
    assert!(
        !raw_generations(storage.as_ref(), RI_MODEL_ID, GHOST_ITEM).contains(&stopped.orphan),
        "B-30: the orphan's ghost row must not be served at the published generation"
    );
    for (id, _) in CORPUS {
        assert!(
            raw_generations(storage.as_ref(), RI_MODEL_ID, id).contains(&stopped.orphan),
            "B-30: every active document is re-embedded into the published generation: {id}"
        );
    }
}

// ── T2: engine abandon ─────────────────────────────────────────────────────

/// T2. A reindex that ends without publishing abandons the orphan it found. The
/// corpus has three documents and the budget admits two, so the RI model is
/// skipped before any work begins. The skip still ends the orphan, leaves the
/// serving generation at S, and deletes the orphan's rows.
#[test]
fn t2_budget_skipped_reindex_abandons_the_orphan_and_keeps_serving() {
    let stopped = stopped_process_with_orphan(RI_MODEL_ID, true);
    assert_eq!(
        stopped.orphan, 2,
        "setup: the orphan is at the serving generation + 1"
    );

    let storage = open_storage(&stopped.config);
    let engine = make_ri_engine(Arc::clone(&storage), &stopped.source);
    let report = engine
        .reindex_with_budget(NOW_MILLIS, &RetrainingBudget::new(2, 30, None))
        .expect("budgeted reindex reports");
    assert!(
        report.completed_model_ids.is_empty(),
        "setup: the budget skips the RI model; report = {report:?}"
    );
    assert!(
        matches!(
            report.skipped_model_ids.get(RI_MODEL_ID),
            Some(RetrainingSkipReason::DocumentLimit { .. })
        ),
        "setup: the RI model is skipped for the document limit; report = {report:?}"
    );

    let building = engine
        .shared_vector_store()
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(RI_MODEL_ID),
        "B-30: a budget-skipped reindex abandons the orphan it owns; building = {building:?}"
    );
    assert_eq!(
        serving_generation(storage.as_ref(), RI_MODEL_ID),
        Some(1),
        "B-30: an unfinished reindex leaves the serving generation where it was (S = 1)"
    );
    assert!(
        !raw_generations(storage.as_ref(), RI_MODEL_ID, GHOST_ITEM).contains(&stopped.orphan),
        "B-30: no row remains at the orphan's generation G"
    );
}

// ── T3: foreign shadow survives ────────────────────────────────────────────

/// T3. A reindex owns only the trainable slots' model IDs. An orphan for a model
/// no slot owns is never acted on: it survives a completed reindex and is still
/// listed building at its generation. This is a guard and passes on the current
/// code.
#[test]
fn t3_completed_reindex_leaves_the_shadow_of_a_model_no_slot_owns() {
    let stopped = stopped_process_with_orphan(FOREIGN_MODEL_ID, false);
    assert_eq!(
        stopped.orphan, 1,
        "setup: a model with no serving generation has its orphan at 1"
    );

    let storage = open_storage(&stopped.config);
    let engine = make_ri_engine(Arc::clone(&storage), &stopped.source);
    engine.reindex(NOW_MILLIS).expect("reindex completes");

    let building = engine
        .shared_vector_store()
        .building_shadow_generations()
        .expect("list building shadows");
    assert_eq!(
        building.get(FOREIGN_MODEL_ID),
        Some(&stopped.orphan),
        "B-30: an owning job never acts on a shadow of a model it does not own; \
         building = {building:?}"
    );
}
