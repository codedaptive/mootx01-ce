// codechi:test rit
use super::*;

// ── T11: engine error after resume ─────────────────────────────────────────

/// T11. A reindex that resumes the orphan and then fails inside its span ends the
/// orphan, and the serving generation stays at S. The fault is the first `record()`
/// read of the pass, which runs after the resume. The span guard in `reindex_impl`
/// ends the shadow on that error, before `settle_owned_shadows` runs.
#[test]
fn t11_failed_reindex_after_resume_abandons_the_orphan() {
    let stopped = stopped_process_with_orphan(RI_MODEL_ID, true);
    assert_eq!(
        stopped.orphan, 2,
        "setup: the orphan is at the serving generation + 1"
    );

    let storage = open_storage(&stopped.config);
    let engine = make_ri_engine(Arc::clone(&storage), &stopped.source);
    stopped.source.arm_record_fault();
    let result = engine.reindex(NOW_MILLIS);
    assert!(
        result.is_err(),
        "setup: the armed record() read fails the reindex; result = {result:?}"
    );

    let building = engine
        .shared_vector_store()
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(RI_MODEL_ID),
        "B-30: a reindex that fails after it resumes the orphan ends that shadow; \
         building = {building:?}"
    );
    assert_eq!(
        serving_generation(storage.as_ref(), RI_MODEL_ID),
        Some(1),
        "B-30: a failed reindex leaves the serving generation where it was (S = 1)"
    );
}

// ── T12: engine error before resume ────────────────────────────────────────

/// T12. A reindex that finds the orphan and then fails before its span resumes it
/// ends the orphan, and the serving generation stays at S. The fault is the pass's
/// corpus listing, which runs after `owned_building_shadows` finds the orphan and
/// before the span that resumes or begins a shadow. No span guard covers this
/// window, so the settle in `settle_owned_shadows` is the only thing that ends it.
#[test]
fn t12_failed_reindex_before_resume_abandons_the_orphan() {
    let stopped = stopped_process_with_orphan(RI_MODEL_ID, true);
    assert_eq!(
        stopped.orphan, 2,
        "setup: the orphan is at the serving generation + 1"
    );

    let storage = open_storage(&stopped.config);
    let engine = make_ri_engine(Arc::clone(&storage), &stopped.source);
    stopped.source.arm_listing_fault();
    let result = engine.reindex(NOW_MILLIS);
    assert!(
        result.is_err(),
        "setup: the armed corpus listing fails the reindex; result = {result:?}"
    );

    let building = engine
        .shared_vector_store()
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(RI_MODEL_ID),
        "B-30: a reindex that fails after it finds the orphan ends that shadow; \
         building = {building:?}"
    );
    assert_eq!(
        serving_generation(storage.as_ref(), RI_MODEL_ID),
        Some(1),
        "B-30: a failed reindex leaves the serving generation where it was (S = 1)"
    );
}
