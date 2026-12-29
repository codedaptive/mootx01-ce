// codechi:test rit
//! The projection above the HNSW threshold is refused at the 40M ceiling.

use super::*;

/// At/above-HNSW-threshold projection for 10_000 × dim=384 must be 73_280_000.
///
/// Verified indirectly: ceiling=40_000_000 (below 73_280_000) refuses the index
/// when hnsw_threshold=100 forces the above-threshold branch.
// slow: 10_000 one-by-one SQLite writes and committed-row mirror reads of
// 384-dim vectors, then the refused query scans the table. Keep 10_000 x 384
// and the 40_000_000-byte ceiling: they pin the 73_280_000-byte projection literal.
// Keep per-row mirrors: batching applies rows in one pass and bumps membership once per model.
// 13-36 s alone (serial runs, 2026-11-05, debug build).
#[test]
fn projection_above_hnsw_threshold_10k_records_dim384_refused_at_ceiling_40m() {
    // Literal inputs:
    //   recordCount=10_000, dim=384 (stride=1_536 bytes)
    //   ceiling=40_000_000 bytes
    // Expected projection (above-threshold formula):
    //   graph_allow = 1_536 + 2_000 + 256 = 3_792
    //   10_000 × (1_536 + 2_000 + 3_792) = 10_000 × 7_328 = 73_280_000 > ceiling → REFUSED.
    const DIM: usize = 384;
    const RECORD_COUNT: usize = 10_000;
    const CEILING: u64 = 40_000_000;
    // hnsw_threshold=100: 10_000 >= 100 → above-threshold branch fires.
    const HNSW_THRESHOLD: u32 = 100;

    let dir = scratch_dir();
    let store = store_with_budget_and_hnsw_threshold(
        dir.path(),
        ResidentIndexBudget::Bytes(CEILING),
        HNSW_THRESHOLD,
    );
    let floats = vec![0.1_f32; DIM];
    for i in 0..RECORD_COUNT {
        let payload = VectorPayload::from_f32(&floats);
        store
            .add_payload(&format!("item-{i}"), 0, &payload, MODEL, "1", FILED_AT)
            .expect("add_payload");
    }

    // Trigger admission.
    let probe = vec![1.0_f32; DIM];
    let results = store
        .find_nearest_float(&probe, MODEL, 1, FloatMetric::Cosine)
        .expect("find_nearest_float must return Ok even when index is refused");

    // Above-threshold projection 73_280_000 > ceiling 40_000_000 → refused.
    assert!(
        !store.float_index_resident(MODEL),
        "above-threshold projection (73_280_000) must be REFUSED at ceiling 40_000_000; \
         if this fails the projection formula has diverged from the expected literal"
    );
    assert!(
        store.admission_refusal_count() > 0,
        "refusal count must be > 0 when above-threshold projection exceeds ceiling"
    );
    // Scan path must still return correct results even after refusal.
    assert!(
        !results.is_empty(),
        "find_nearest_float must return results from the scan path after a projection refusal"
    );
}
