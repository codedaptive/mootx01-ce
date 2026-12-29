// codechi:test zit
//! The generation count stays bounded across reindex cycles.

use super::*;

// ── BOUND — generation count stays bounded across successive reindex cycles ──
//
// Drives CYCLE_COUNT successive full shadow-swap cycles (begin → write →
// publish → reclaim) against one model and asserts the governing invariant:
//
//   After a completed cycle-plus-reclaim, exactly ONE distinct generation
//   exists in the vectors table and the total row count equals VECTORS_PER_CYCLE.
//   Neither metric grows with the cycle number.
#[test]
fn bound_generation_count_stays_bounded_across_reindex_cycles() {
    const MODEL: &str = "bound-measurement";
    const CYCLE_COUNT: usize = 12;
    const VECTORS_PER_CYCLE: usize = 5;

    let (_scratch, path) = tmp_db();
    let (store, storage) = open_store_with_storage(&path);

    // Seed the initial serving generation (generation 0).
    // Subsequent cycles replace these rows via shadow swap.
    for i in 0..VECTORS_PER_CYCLE {
        let e = Engram::new((i as u64 + 1) * 0x1111, 0, 0, 0);
        store
            .add_vector(&format!("item-{i}"), &e, MODEL, "v1", FILED_AT)
            .expect("add initial vector");
    }

    eprintln!(
        "BOUND TEST — {CYCLE_COUNT} cycles, {VECTORS_PER_CYCLE} vectors/cycle"
    );
    eprintln!("Iteration | Distinct Generations | Total Rows");

    for cycle in 1..=CYCLE_COUNT {
        // Open a new shadow generation.
        store
            .begin_shadow_generation(&[MODEL])
            .expect("begin shadow");

        // Write the full item set into the shadow. Using the same item IDs as
        // the previous serving generation simulates a normal full reindex where
        // all items are re-embedded into the new model generation.
        for i in 0..VECTORS_PER_CYCLE {
            let e = Engram::new((cycle as u64 * 1000 + i as u64) * 0x1111, 0, 0, 0);
            store
                .add_vector(
                    &format!("item-{i}"),
                    &e,
                    MODEL,
                    "v2",
                    FILED_AT + cycle as i64,
                )
                .expect("add shadow vector");
        }

        // Promote the shadow to serving.
        store
            .publish_shadow_generation(&[MODEL])
            .expect("publish shadow");

        // Reclaim the old serving generation's rows.
        store
            .reclaim_superseded_generations(None)
            .expect("reclaim");

        // Measure what is physically on disk after reclaim.
        let (distinct_gens, total_rows) = raw_generation_stats(&storage, MODEL);

        eprintln!("{cycle} | {distinct_gens} | {total_rows}");

        // The bound: exactly one generation and exactly VECTORS_PER_CYCLE rows
        // survive a completed swap + reclaim.
        assert_eq!(
            distinct_gens, 1,
            "Cycle {cycle}: expected 1 distinct generation after reclaim; got {distinct_gens}"
        );
        assert_eq!(
            total_rows, VECTORS_PER_CYCLE,
            "Cycle {cycle}: expected {VECTORS_PER_CYCLE} total rows after reclaim; \
             got {total_rows}"
        );
    }
}
