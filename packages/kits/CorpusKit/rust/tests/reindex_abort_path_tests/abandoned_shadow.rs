// codechi:test zit
use super::*;

// ── all four assertions ──────────────────────────────────────────────────

/// Scenario: first reindex succeeds (serving_gen=1, 6 vectors). Then the
/// source is armed to throw on the next record() call, so the second reindex
/// fails inside training (`train_trainable_slots_impl`, after begin_shadow_generation, before
/// any shadow vectors are written, and before the publish transaction).
///
/// Expected state after the failed second reindex:
///
///   c4a. The error propagates: reindex returns Err, not Ok.
///
///   c4b. shadow_state is NOT 'building'. Without the abandon call, the registry row is
///        left with shadow_state='building'. abandon_shadow_generation sets
///        shadow_state to NULL.
///
///   c4c. serving_generation remains 1: the old generation still serves.
///
///   c4d. vector count remains 6: no vectors are stranded at the shadow generation.
///
/// Without the abandon call, shadow_state stays 'building' and this test fails.
/// A shadow left 'building' after the pass is the third state the rule forbids: a
/// building shadow ends only by publish or abandon (CORPUSKIT_SPEC B-30, Abandon;
/// SYNAPSEKIT_SPEC B-16d).
#[test]
fn c4_failed_reindex_abandons_orphaned_shadow() {
    let (storage, _guard) = make_scratch_storage();
    let source = FaultSource::new();
    source.put("doc-1", "the quick brown fox jumps over the lazy dog");
    source.put("doc-2", "machine learning and natural language processing");
    source.put("doc-3", "cats and dogs are common household pets");

    let engine = make_abort_test_engine(Arc::clone(&storage), Arc::clone(&source));

    // ── First reindex: success — establishes serving_gen=1, 6 vectors ────────
    engine.reindex(NOW_MILLIS).expect("first reindex");

    let gen1 = serving_generation(&*storage, RI_MODEL_ID);
    assert_eq!(gen1, Some(1), "setup: serving_generation must be 1 after first reindex");

    let count_after_first = vector_row_count(&*storage, RI_MODEL_ID);
    assert_eq!(
        count_after_first,
        3 * LANES_PER_ITEM,
        "setup: 3 items × {LANES_PER_ITEM} lane(s) after first reindex"
    );

    // ── Arm fault: next record() call throws ─────────────────────────────────
    // This fires inside training (`train_trainable_slots_impl`) on the second reindex, which runs
    // after begin_shadow_generation. The shadow is open (shadow_state='building')
    // when the error propagates.
    source.arm_fault();

    // ── Second reindex: must return Err ────────────────────────────────
    // Without the abandon call, shadow_state stays 'building' in the registry.
    // abandon_shadow_generation is called, shadow_state cleared.
    let result = engine.reindex(NOW_MILLIS);
    assert!(
        result.is_err(),
        "c4a: second reindex must return Err when the source fails"
    );

    // ── shadow_state must NOT be 'building' ─────────────────────────────
    // Without the abandon call, shadow_state stays 'building' and this assertion
    // fails. With the abandon call, shadow_state is NULL (None here).
    let state = shadow_state(&*storage, RI_MODEL_ID);
    assert_ne!(
        state.as_deref(),
        Some("building"),
        "c4b: shadow_state must not be 'building' after a failed reindex — \
         pre-fix this was 'building' (orphaned third state). Got: {:?}",
        state
    );

    // ── serving_generation unchanged — old generation still serves ───────
    let gen_after_fail = serving_generation(&*storage, RI_MODEL_ID);
    assert_eq!(
        gen_after_fail,
        Some(1),
        "c4c: serving_generation must remain 1 when second reindex fails before publish"
    );

    // ── vector count unchanged — no vectors stranded at shadow gen ────────
    let count_after_fail = vector_row_count(&*storage, RI_MODEL_ID);
    assert_eq!(
        count_after_fail,
        3 * LANES_PER_ITEM,
        "c4d: vector count must remain 3 × {LANES_PER_ITEM} — no shadow vectors stranded at invisible generation"
    );
}
