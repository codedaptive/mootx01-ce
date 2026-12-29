// codechi:test rit
// 4: read counts, and the shared pool a second call reuses.

use genius_locus_kit::recall::{GLKRecallResult, GLKRecallScoring};
use genius_locus_kit::recall_ranker::RecallFormula;
use locus_kit::filter::HydrationLevel;

use super::four_drawer;
use super::support::{compare, frame, request, NOW};

#[test]
fn read_counts_and_the_shared_pool() {
    let fixture = four_drawer();
    let (coord, h) = (&fixture.coord, &fixture.handle);
    let structured = request(&fixture, GLKRecallScoring::Raw, HydrationLevel::Structured, RecallFormula::Raw, "memory_search");
    let cold = compare(&fixture, structured, false, "read counts", NOW + 1000).0.expect("counts");
    println!("RECALL_PLAN_READS structured raw cold={cold:?}");
    assert_eq!(cold.pool_loads, 1);
    assert!(cold.engram_batch_reads <= 1);
    assert_eq!(cold.dense_fill_signal_batches, cold.dense_fill_calls, "one payload batch per dense signal");
    assert_eq!(cold.per_id_vector_reads + cold.per_id_payload_reads, 0);
    assert_eq!(cold.frame_scans, 0, "a question scans no frame");
    // The routed second call: same question, another door, within the window.
    let shaped = request(&fixture, GLKRecallScoring::Raw, HydrationLevel::Structured, RecallFormula::Raw, "recall_shaped");
    let warm_result = coord.recall_scored(h, shaped.clone(), NOW + 2000).expect("warm");
    let warm = coord.last_recall_read_counts(h).expect("counts");
    assert_eq!((warm.pool_loads, warm.lexical_reads, warm.dense_nearest_reads), (0, 0, 0),
               "the second call reads no lane and no pool (got {warm:?})");
    // Past the window the same call reads again and returns the same order.
    let cold_result = coord.recall_scored(h, shaped.clone(), NOW + 2000 + 31_000).expect("cold again");
    assert_eq!(coord.last_recall_read_counts(h).expect("counts").pool_loads, 1, "past the window the call reads");
    let ids = |r: &GLKRecallResult| r.hits.iter().map(|x| x.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&warm_result), ids(&cold_result), "the shared pool returns a cold call's order");
    // A capture between two calls invalidates the shared pool.
    coord.recall_scored(h, shaped.clone(), NOW + 40_000).expect("warm again");
    coord.capture(h, frame("doc4 queryword omega", "eq-room"), NOW + 40_001).expect("capture");
    coord.recall_scored(h, shaped, NOW + 40_002).expect("after capture");
    assert_eq!(coord.last_recall_read_counts(h).expect("counts").pool_loads, 1, "a write between two calls makes the next one read");
}
