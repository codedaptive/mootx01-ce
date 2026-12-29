// codechi:test rit
//! The projection below the HNSW threshold is admitted at the 40M ceiling.

use super::*;

// ─────────────────────────────────────────────────────────────────────────────
// Behaviour (d): projection literals
// ─────────────────────────────────────────────────────────────────────────────
//
// These tests verify the exact byte figures the projection formula computes for
// recordCount=10_000, dim=384 (stride=1_536 bytes per float32 record):
//
//   OVERHEAD = 2_000 bytes/record: the fixed per-record allowance the projection
//   adds above the packed stride. No measurement of it is recorded in code or
//   the SPEC, so these tests pin the arithmetic only.
//
//   At or above the HNSW threshold the projection counts the stride twice: once
//   in the base term (stride + OVERHEAD), and once inside graph_allow
//   (stride + OVERHEAD + 256 bytes/record), which covers the HNSW graph's own
//   flat copy of the vector (`HNSWIndex` keeps every vector in one flat array)
//   plus the neighbour lists and per-node bookkeeping.
//
//   Below HNSW threshold:
//     projected = 10_000 × (1_536 + 2_000) = 10_000 × 3_536 = 35_360_000
//
//   At/above HNSW threshold:
//     graph_allow = 1_536 + 2_000 + 256 = 3_792
//     projected = 10_000 × (1_536 + 2_000 + 3_792) = 10_000 × 7_328 = 73_280_000
//
// The discrimination ceiling sits between the two projections: 40_000_000.
//   - Below threshold (hnsw_threshold=50_000):  35_360_000 < 40_000_000 → ADMITTED.
//   - Above threshold (hnsw_threshold=100):      73_280_000 > 40_000_000 → REFUSED.
//
// If the formula drifts, the admitted/refused assertion flips.

/// Below-HNSW-threshold projection for 10_000 × dim=384 must be 35_360_000.
///
/// Verified indirectly: ceiling=40_000_000 (above 35_360_000) admits the index
/// when hnsw_threshold=50_000 forces the below-threshold branch.
// slow: 10_000 one-by-one SQLite writes and committed-row mirror reads of
// 384-dim vectors, then an admitted index build. Keep 10_000 x 384 and the
// 40_000_000-byte ceiling: they pin the 35_360_000-byte projection literal.
// Keep per-row mirrors: batching applies rows in one pass and bumps membership once per model.
// 15-22 s alone (serial runs, 2026-11-05, debug build).
#[test]
fn projection_below_hnsw_threshold_10k_records_dim384_admitted_at_ceiling_40m() {
    // Literal inputs:
    //   recordCount=10_000, dim=384 (stride=1_536 bytes)
    //   ceiling=40_000_000 bytes
    // Expected projection (below-threshold formula):
    //   10_000 × (1_536 + 2_000) = 35_360_000 < ceiling → ADMITTED.
    const DIM: usize = 384; // stride = 384 × 4 = 1_536 bytes
    const RECORD_COUNT: usize = 10_000;
    const CEILING: u64 = 40_000_000;
    // hnsw_threshold=50_000: 10_000 < 50_000 → below-threshold branch fires.
    const HNSW_THRESHOLD: u32 = 50_000;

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
    store
        .find_nearest_float(&probe, MODEL, 1, FloatMetric::Cosine)
        .expect("find_nearest_float");

    // Below-threshold projection 35_360_000 < ceiling 40_000_000 → admitted.
    assert!(
        store.float_index_resident(MODEL),
        "below-threshold projection (35_360_000) must be ADMITTED at ceiling 40_000_000; \
         if this fails the projection formula has diverged from the expected literal"
    );
    assert_eq!(
        store.admission_refusal_count(),
        0,
        "no refusals expected when below-threshold projection fits under ceiling"
    );
}
