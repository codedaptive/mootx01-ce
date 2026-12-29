// codechi:test zit
use super::*;

// ── failure during reindex leaves prior generation serving ─────────────

/// After one successful reindex (serving_gen=1), arming the source to fail
/// causes the second reindex to fail after begin_shadow_generation but before
/// the publish transaction. The error propagates and serving_generation
/// remains at 1 — the old generation is intact.
///
/// The failure fires inside training (`train_trainable_slots_impl`, which calls source.record()
/// for each content ID), which is called after begin_shadow_generation in the
/// new reindex flow. This verifies that the publish transaction is the only
/// commit point: a failure between begin and publish leaves the estate safe.
#[test]
fn c3_reindex_failure_leaves_old_generation_serving() {
    let (storage, _guard) = make_scratch_storage();
    let source = FaultSource::new();
    source.put("stable-1", "the universe is expanding outward");
    source.put("stable-2", "black holes bend spacetime significantly");

    let engine = make_ri_engine(Arc::clone(&storage), Arc::clone(&source));

    // First reindex succeeds — establishes serving_gen=1.
    engine.reindex(NOW_MILLIS).expect("first reindex");
    let gen_after_first = serving_generation(&*storage, RI_MODEL_ID);
    assert_eq!(
        gen_after_first,
        Some(1),
        "c3: serving_generation is 1 after first successful reindex"
    );

    // Arm the source to fail on the next record() call. This fires inside
    // training (`train_trainable_slots_impl`, after begin_shadow_generation), causing
    // the second reindex to abort before the publish transaction.
    source.arm_fault();

    // Second reindex must propagate the source error.
    let result = engine.reindex(NOW_MILLIS);
    assert!(
        result.is_err(),
        "c3: second reindex must fail when the source returns an error"
    );

    // serving_generation must remain 1 — the prior generation is intact.
    let gen_after_fail = serving_generation(&*storage, RI_MODEL_ID);
    assert_eq!(
        gen_after_fail,
        Some(1),
        "c3: serving_generation must remain 1 when the second reindex fails before it publishes"
    );
}

#[test]
fn bounded_reindex_expired_and_inflight_cancellation_preserve_serving_basis() {
    use corpus_kit::RetrainingSkipReason;
    for cancel_at in [0usize, 1, 4] {
        let (storage, _guard) = make_scratch_storage();
        let source = FaultSource::new();
        for (id,text) in [("a","birthday birthday March family"),("b","travel train travel"),("c","work acme work")] {
            source.put(id,text);
        }
        let engine = make_ri_engine(storage.clone(),source.clone());
        engine.reindex(NOW_MILLIS).unwrap();
        let generation = serving_generation(storage.as_ref(),RI_MODEL_ID);
        let bases = engine.provider_generations();
        source.put("a","different replacement vocabulary telescope galaxy orbit");
        let budget = RetrainingBudget::new(10,30, if cancel_at == 0 { Some(std::time::Instant::now()) } else { None });
        if cancel_at != 0 { *source.cancel_after_reads.lock().unwrap() = Some((budget.clone(),cancel_at)); }
        let report = engine.reindex_with_budget(NOW_MILLIS+1,&budget).unwrap();
        assert!(report.completed_model_ids.is_empty());
        assert_eq!(report.skipped_model_ids.get(RI_MODEL_ID),Some(&if cancel_at == 0 { RetrainingSkipReason::DeadlineExceeded } else { RetrainingSkipReason::Cancelled }));
        assert_eq!(serving_generation(storage.as_ref(),RI_MODEL_ID),generation);
        assert_eq!(engine.provider_generations(),bases,"live basis must match retained vectors after cancellation at read {cancel_at}");
        assert_eq!(vector_row_count(storage.as_ref(),RI_MODEL_ID),3*LANES_PER_ITEM,"aborted shadow rows removed");
        drop(engine);
        let reopened = make_ri_engine(storage,source);
        assert_eq!(reopened.provider_generations(),bases,"durable basis must match retained vectors after reopen");
    }
}
