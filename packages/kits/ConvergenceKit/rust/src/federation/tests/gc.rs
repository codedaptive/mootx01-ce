// codechi:test rit
//! Tombstone GC: the retention window, the 24 h interval and the sentinel row.
//! Past 150 lines: the tests of one behaviour, tombstone GC, under the 300-line limit for test files.

use super::*;
use super::support::*;

// ── tombstone GC tests ───────────────────────────────────────────────────

/// GC compacts a tombstone that is past the 90 d retention window.
#[test]
fn gc_compact_when_due() {
    let storage = make_gc_storage();
    let row_store = storage.row_store();

    let now_ms: i64 = 10_000_000_000;
    // Tombstone physical time: just past the 90 d retention boundary.
    let past_retention_ms = now_ms - TOMBSTONE_GC_RETENTION_SECS * 1_000 - 1;
    let old_hlc = HLC { physical_time: past_retention_ms, logical_count: 0, node_id: 1 };

    // Write a tombstone entry for a fake row.
    let row_key = Uuid::new_v4();
    write_fed_tombstone_hlc(&row_store, "test_items", &row_key, old_hlc)
        .expect("write tombstone");
    assert_eq!(count_tombstones(&row_store), 1, "tombstone must exist before GC");

    // Sentinel = 0 (no prior GC run) → interval check passes immediately.
    gc_if_due(&row_store, now_ms).expect("gc_if_due");

    assert_eq!(
        count_tombstones(&row_store),
        0,
        "tombstone older than 90 d must be compacted"
    );
    // Sentinel must be updated to now_ms.
    assert_eq!(
        read_gc_sentinel_ms(&row_store).expect("read gc sentinel"),
        now_ms,
        "sentinel must record the GC run timestamp"
    );
}

/// GC skips compaction when the 24 h interval has not elapsed.
#[test]
fn gc_skip_when_not_due() {
    let storage = make_gc_storage();
    let row_store = storage.row_store();

    let now_ms: i64 = 10_000_000_000;
    // Old tombstone — past retention, would be compacted if GC ran.
    let past_retention_ms = now_ms - TOMBSTONE_GC_RETENTION_SECS * 1_000 - 1;
    let old_hlc = HLC { physical_time: past_retention_ms, logical_count: 0, node_id: 1 };
    let row_key = Uuid::new_v4();
    write_fed_tombstone_hlc(&row_store, "test_items", &row_key, old_hlc)
        .expect("write tombstone");

    // Sentinel = 1 second ago — interval has NOT elapsed (need 24 h = 86_400_000 ms).
    write_gc_sentinel_ms(&row_store, now_ms - 1_000);

    gc_if_due(&row_store, now_ms).expect("gc_if_due");

    assert_eq!(
        count_tombstones(&row_store),
        1,
        "tombstone must survive when GC interval has not elapsed"
    );
}

/// A tombstone inside the 90 d retention window is kept by compact.
#[test]
fn gc_inside_retention_survives() {
    let storage = make_gc_storage();
    let row_store = storage.row_store();

    let now_ms: i64 = 10_000_000_000;
    // Recent tombstone: 1 day ago — well within the 90 d window.
    let recent_ms = now_ms - 86_400_000;
    let recent_hlc = HLC { physical_time: recent_ms, logical_count: 0, node_id: 1 };
    let row_key = Uuid::new_v4();
    write_fed_tombstone_hlc(&row_store, "test_items", &row_key, recent_hlc)
        .expect("write recent tombstone");

    // Sentinel = 0 → GC interval passes; compact will run.
    gc_if_due(&row_store, now_ms).expect("gc_if_due");

    assert_eq!(
        count_tombstones(&row_store),
        1,
        "tombstone inside the 90 d retention window must not be compacted"
    );
}

/// The GC sentinel row survives tombstone_compact (it has is_deleted = 0).
///
/// `tombstone_compact` queries `WHERE is_deleted = 1`. The sentinel row has
/// `is_deleted = 0`, so the query never sees it — it cannot be accidentally
/// swept even when compact is called directly.
#[test]
fn gc_sentinel_survives_compaction() {
    let storage = make_gc_storage();
    let row_store = storage.row_store();

    let now_ms: i64 = 10_000_000_000;
    write_gc_sentinel_ms(&row_store, now_ms);

    // Run compact with no tombstones — sentinel must be untouched.
    tombstone_compact(&row_store, now_ms);

    let sentinel_ms = read_gc_sentinel_ms(&row_store).expect("read gc sentinel");
    assert_eq!(
        sentinel_ms, now_ms,
        "sentinel row must survive tombstone_compact (is_deleted = 0 is invisible to the sweep)"
    );
}

/// Full-width HLC regression at 2026-era wall-clock magnitude: a tombstone
/// from 1 day ago must NOT be compacted when now_ms is above 2^40 (≈ 1.0995e12
/// ms), where a 40-bit physical-time mask would wrap. Compaction compares the
/// full `sync_hlc_wire` physical time against the cutoff with no mask, so a
/// tombstone this recent stays inside the 90 d retention window.
#[test]
fn gc_2026_scale_packed_hlc_regression() {
    let storage = make_gc_storage();
    let row_store = storage.row_store();

    // 2026-era wall-clock ms, above 2^40 = 1_099_511_627_776.
    // Full-width storage does not truncate at this magnitude.
    let now_ms: i64 = 1_766_779_200_000;

    // Tombstone minted 1 day ago, at real 2026-era magnitude.
    let tombstone_physical = now_ms - 86_400_000; // 1 day ago, still within 90 d
    let recent_hlc = HLC { physical_time: tombstone_physical, logical_count: 0, node_id: 1 };
    let row_key = Uuid::new_v4();
    write_fed_tombstone_hlc(&row_store, "test_items", &row_key, recent_hlc)
        .expect("write 2026-scale tombstone");

    // Sentinel = 0 → GC runs.
    gc_if_due(&row_store, now_ms).expect("gc_if_due");

    assert_eq!(
        count_tombstones(&row_store),
        1,
        "2026-scale tombstone 1 day old must survive (within 90 d retention) at \
         real magnitude — full-width sync_hlc_wire compared unmasked against the cutoff"
    );

    // Also verify the invariant directly: retention must strictly exceed the
    // slot-eviction long window (30 d = 2_592_000 s).
    // If this assertion fails, the constants drifted and the GC window is broken.
    let slot_eviction_long_window_secs: i64 = 30 * 24 * 3_600; // 2_592_000 s
    assert!(
        TOMBSTONE_GC_RETENTION_SECS > slot_eviction_long_window_secs,
        "TOMBSTONE_GC_RETENTION_SECS ({}) must strictly exceed the slot-eviction \
         long window ({}) — equality is insufficient (race at window boundary)",
        TOMBSTONE_GC_RETENTION_SECS,
        slot_eviction_long_window_secs
    );
}
