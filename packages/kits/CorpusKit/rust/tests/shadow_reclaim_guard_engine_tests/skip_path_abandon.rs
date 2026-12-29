// codechi:test rit
use super::*;

// ── T5: skip path abandon failure ──────────────────────────────────────────

/// T5. A budgeted reindex whose training is cancelled takes the skip path in
/// `reindex_impl`, which abandons the shadow this pass began. The registry fault
/// makes that abandon fail. The failure must reach the caller as the returned
/// error. Returning the skip report would hide a shadow left building: this pass
/// began the shadow itself, so it is not in `owned` and `settle_owned_shadows`
/// never retries it (B-30). The entry point is the public `reindex_with_budget`.
#[test]
fn t5_budget_skip_whose_abandon_fails_returns_the_abandon_error_not_the_skip_report() {
    let (config, _scratch) = scratch_configuration();
    let armed = Arc::new(AtomicBool::new(false));
    let storage: Arc<dyn Storage> = Arc::new(FaultingStorage {
        inner: open_storage(&config),
        armed: Arc::clone(&armed),
    });
    let inner = Source::new();
    for (id, text) in CORPUS {
        inner.put(id, text);
    }
    // The document limit admits all three documents, so the skip comes from the
    // cancellation the source raises during training, not from the admission check.
    let budget = RetrainingBudget::new(3, 30, None);
    let source = Arc::new(SkipPathFaultSource {
        inner,
        armed: Arc::clone(&armed),
        budget: budget.clone(),
        fired: AtomicBool::new(false),
    });
    let engine = make_ri_engine_over(
        Arc::clone(&storage),
        Arc::clone(&source) as Arc<dyn CorpusContentSource>,
    );

    let result = engine.reindex_with_budget(NOW_MILLIS, &budget);

    assert!(
        source.fired.load(Ordering::SeqCst),
        "setup: training read a record, which armed the fault and cancelled the budget"
    );
    assert!(
        result.is_err(),
        "B-30: a skip whose abandon fails returns the abandon's error, not the skip \
         report over a shadow left building; result = {result:?}"
    );
    assert!(
        matches!(
            &result,
            Err(CorpusKitError::StoreUnavailable(text)) if text.contains(SKIP_ABANDON_FAULT)
        ),
        "B-30: the returned error is the abandon's own StoreUnavailable and carries the \
         injected fault text {SKIP_ABANDON_FAULT}; result = {result:?}"
    );

    // The error was honest: with the fault disarmed the shadow this pass began is
    // still listed building, which is the state the error reported.
    armed.store(false, Ordering::SeqCst);
    let building = engine
        .shared_vector_store()
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        building.contains_key(RI_MODEL_ID),
        "B-30: the shadow whose abandon failed is still building, so the error was \
         the truth; building = {building:?}"
    );
}
