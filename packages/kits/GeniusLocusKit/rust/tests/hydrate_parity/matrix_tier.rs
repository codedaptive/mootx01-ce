// codechi:test rit
// Test 2: the matrix tier rebuilt from a hydrated estate matches the source
// tier, with full-precision HLC equality and both rebuild passes run.

use genius_locus_kit::audit::UnifiedAuditLog;
use genius_locus_kit::{bridge_audit_event, glk_flush, open_hydrating, MatrixTier};
use locus_kit::estate_types::OwnerCredentials;
use substrate_types::hlc::HLC;

use super::support::{make_capture_frame, make_in_memory, make_sqlite, open_estate_on_storage, NOW};

// MARK: - Test 2: Matrix tier state equivalence

/// Assert that the matrix tier built from a hydrated estate has:
///   - live_row_count > 0 (rows were indexed)
///   - last_hlc != HLC::ZERO (audit events were processed)
///   - temporal_watermark_hlc != HLC::ZERO (rebuild_temporal ran)
///
/// A zero temporal_watermark_hlc indicates that MatrixTier::full_rebuild
/// only ran rebuild() (pass 1) but not rebuild_temporal() (pass 2) —
/// a correctness regression.
#[test]
fn hydrate_round_trip_matrix_tier_equivalence() {
    let (sqlite, _scratch) = make_sqlite();

    let owner = OwnerCredentials::new("owner-hydrate-rt-2");

    // ── Build source estate with 4 captures ───────────────────────────
    let source_storage = make_in_memory();
    let (source_coord, source_handle) =
        open_estate_on_storage(source_storage.clone(), owner.clone());

    for i in 0..4 {
        source_coord
            .capture(
                &source_handle,
                make_capture_frame(&format!("matrix tier parity test content row {i}")),
                // Increment `now` per capture so each gets a distinct HLC tick.
                NOW + i,
            )
            .expect("capture");
    }

    // Build source tier by feeding its audit log, for comparison.
    let source_drawers = source_coord
        .all_drawers(&source_handle)
        .expect("all_drawers");
    let mut source_log = UnifiedAuditLog::new();
    {
        let estate_ref = source_coord
            .estate_for(&source_handle)
            .expect("estate_for");
        for drawer in &source_drawers {
            let events = estate_ref.audit_trail(&drawer.id).expect("audit_trail");
            for event in &events {
                for entry in bridge_audit_event(event) {
                    source_log.add(entry);
                }
            }
        }
    }
    let source_tier = MatrixTier::full_rebuild(&source_log, &std::collections::HashMap::new());

    // ── Flush to SQLite ────────────────────────────────────────────────
    glk_flush(source_storage.as_ref(), &sqlite)
        .expect("glk_flush source → sqlite");

    // ── Hydrate into fresh in-memory ───────────────────────────────────
    let fresh_storage = make_in_memory();
    let hydrated = open_hydrating(fresh_storage, &sqlite, owner.clone(), NOW)
        .expect("open_hydrating");

    let hydrated_tier = hydrated.matrix_tier;

    // ── Assert matrix tier equivalence ────────────────────────────────

    // live_row_count: both saw 4 captures.
    assert_eq!(
        hydrated_tier.live_row_count, source_tier.live_row_count,
        "live_row_count mismatch after hydration: source={} hydrated={}",
        source_tier.live_row_count, hydrated_tier.live_row_count,
    );

    // last_hlc must be non-zero on the source.
    // HLC::ZERO is the "no events processed" sentinel (MatrixTier default).
    assert_ne!(
        source_tier.last_hlc,
        HLC::ZERO,
        "source tier last_hlc should be non-zero after 4 captures"
    );

    // last_hlc must be non-zero on the hydrated tier after audit log rebuild.
    assert_ne!(
        hydrated_tier.last_hlc,
        HLC::ZERO,
        "hydrated tier last_hlc should be non-zero after rebuild from audit log"
    );

    // Exact HLC equality: the Rust SQLite audit table stores physical_time,
    // logical_count, and node_id as separate INTEGER columns (in addition to
    // the packed ordering key). decode_audit reconstructs HLC from those three
    // columns, so no precision is lost through the SQLite round-trip regardless
    // of the physical_time magnitude.
    //
    // This assertion confirms that the full HLC — all three fields — survives identical after
    // flush-to-SQLite then hydrate-back-to-InMemory. Any regression in storing
    // or reading the three audit columns would surface here.
    assert_eq!(
        hydrated_tier.last_hlc,
        source_tier.last_hlc,
        "hydrated last_hlc must exactly equal source last_hlc after SQLite round-trip: \
         source={:?} hydrated={:?}",
        source_tier.last_hlc,
        hydrated_tier.last_hlc,
    );

    // temporal_watermark_hlc must be non-zero on the hydrated tier.
    // This validates that full_rebuild ran BOTH passes:
    //   Pass 1 (rebuild)          → sets last_hlc, live_row_count, F/O/C
    //   Pass 2 (rebuild_temporal) → sets temporal_watermark_hlc, T
    // A zero value means pass 2 was skipped — that is a bug.
    assert_ne!(
        hydrated_tier.temporal_watermark_hlc,
        HLC::ZERO,
        "hydrated tier temporal_watermark_hlc must be non-zero; \
         a zero value means MatrixTier::full_rebuild skipped rebuild_temporal (pass 2)"
    );
}
