// codechi:test rit
// MARK: - S106: an explicit rebuild that joins a held refresh pass installs its own clock
// Past 150 lines: one test with the fixture rows and decay checks only it uses.

use genius_locus_kit::matrix::MatrixRefreshDisposition;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{AuditEvent, Storage};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use substrate_types::hlc::HLC;
use uuid::Uuid;

use super::support::NOW_MS;

// The one timeout in this section is a watchdog on the latches. It expires only when
// an expected event never happens, so a passing run never waits on it.
const WATCHDOG: Duration = Duration::from_secs(5);

// The S106 vector. T1 is the clock of the held refresh pass; T2 is the clock of the
// explicit rebuild, 60 days later. The Swift twin uses the same instants, as
// Date(timeIntervalSince1970: 1_790_000_000) and Date(timeIntervalSince1970: 1_795_184_000).
const T1_MS: i64 = 1_790_000_000_000;
const T2_MS: i64 = 1_795_184_000_000;

// The two capture audit rows of the S106 vector. They match the Swift fixture
// `fixedAuditContributions` in IDs, clocks, bitmaps, anchors and actor. Capture A is 60 s
// before T1 and capture B is at T1, so the two temporal captures are 60_000 ms apart, and
// both are at or before T1. Each decays by exactly 60 days between T1 and T2. Each capture
// has three nonzero bitmap fields and a lattice anchor, so each carries four O coordinates
// (six O pairs) and four T entries. The anchor's Q-ID pointer is 0, which is null: the
// bridge emits no wikidataQID entry for it, so no Q-ID coordinate enters O or T.
fn fixed_capture_row(
    event_id: &str,
    row_id: &str,
    physical_time: i64,
    bitmaps: (i64, i64, i64),
    udc_code: u64,
    estate: Uuid,
) -> AuditEvent {
    AuditEvent {
        event_id: Uuid::parse_str(event_id).expect("fixed event id"),
        estate_uuid: estate,
        row_id: Uuid::parse_str(row_id).expect("fixed row id"),
        hlc: HLC { physical_time, logical_count: 0, node_id: 1 },
        verb: "capture".to_string(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: bitmaps.0,
        after_operational: bitmaps.1,
        after_provenance: bitmaps.2,
        before_lattice_anchor: None,
        after_lattice_anchor: udc_code,
        // Q-ID pointer 0 is null. The Swift fixture's `LatticeAnchor(udcCode:)` defaults
        // qidPointer to 0, and its before anchor is nil, which is `None` here.
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: "capture".to_string(),
        reason: None,
    }
}

// A storage-backed estate that also returns its storage. The test files its audit
// rows on that storage before the refresh pass reads them.
fn open_stored_with_storage() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_MS, None).unwrap());
    let storage = store.storage().expect("in-memory drawer store is storage-backed");
    let mut coord = EstateCoordinator::new();
    let h = coord
        .open(store, OwnerCredentials::new("stored-owner"), 0, 100)
        .expect("open stored estate");
    (coord, h, storage)
}

// Every cell of `at_t1` must project at `at_t2` as `factor` times its t1 value. An
// empty reference, or a t2 map with a different cell set, fails the check, so the
// comparison cannot pass vacuously.
fn assert_decayed_by<K: Eq + std::hash::Hash>(
    label: &str,
    at_t1: &HashMap<K, f64>,
    at_t2: &HashMap<K, f64>,
    factor: f64,
) {
    assert!(!at_t1.is_empty(), "{label}: the t1 reference must be nonempty");
    assert_eq!(at_t2.len(), at_t1.len(), "{label}: t2 must project the same cells as t1");
    for (key, v1) in at_t1 {
        let v2 = at_t2
            .get(key)
            .unwrap_or_else(|| panic!("{label}: a t1 cell is missing at t2"));
        let expected = factor * v1;
        assert!(
            (v2 - expected).abs() <= 1e-12 * v1.abs().max(1.0),
            "{label}: t2 value {v2} is not {factor} times the t1 value {v1}"
        );
    }
}

// Checks that `actual` holds exactly the `expected` values as a multiset. Both sides are
// sorted by `total_cmp` and compared within 1e-12. The check needs no key construction,
// and an empty map fails it because the lengths differ.
fn assert_cell_multiset(label: &str, actual: impl Iterator<Item = f64>, expected: &[f64]) {
    let mut got: Vec<f64> = actual.collect();
    let mut want: Vec<f64> = expected.to_vec();
    got.sort_by(f64::total_cmp);
    want.sort_by(f64::total_cmp);
    assert_eq!(
        got.len(),
        want.len(),
        "{label}: expected {} decayed cells, got {}",
        want.len(),
        got.len()
    );
    for (value, target) in got.iter().zip(want.iter()) {
        assert!(
            (value - target).abs() < 1e-12,
            "{label}: cell {value} != expected {target}"
        );
    }
}

// The hand-derived t2 projection of the S106 fixture, worked out from the two captures.
//
// O weights each bundle pair by 2^(-age/60 d), with age taken from the bundle's capture
// clock. Bundle A is 60 s before T1, so its six O cells are 2^(-1/86400) at t1 and
// 0.5 * 2^(-1/86400) at t2. Bundle B is at T1, so its six O cells are 1 at t1 and 0.5 at t2.
//
// T weights a pair by 2^(-age/30 d), with age taken from the newer entry. The eight capture
// entries (one per field) form C(8, 2) = 28 pairs, and all 28 fall in lag bucket 1, because
// a same-clock pair clamps to one minute and a 60 s pair is one minute. Six pairs have
// bundle A as their newer entry: 2^(-1/43200) at t1 and 0.25 * 2^(-1/43200) at t2. The other
// 22 have bundle B as their newer entry: 1 at t1 and 0.25 at t2.
fn expected_co_occurrence_at_t2() -> Vec<f64> {
    [vec![0.4999959887476842; 6], vec![0.5; 6]].concat()
}

fn expected_temporal_at_t2() -> Vec<f64> {
    [vec![0.24999598876377435; 6], vec![0.25; 22]].concat()
}

// S106. The held t1 pass is started by the production request and parked before it
// decays or publishes. The explicit rebuild at t2 runs on this thread and must join
// that pass. The releaser releases the pass only after the join is observed. The
// installed tier must then be stamped t2, and its decayed cells must be the t1 cells
// scaled by the exact 60-day factor (0.5 for co-occurrence, 0.25 for temporal). The
// installed cells are also compared with the hand-derived t2 multisets.
#[test]
fn rebuild_joining_held_pass_installs_own_now() {
    let (mut coord, h, storage) = open_stored_with_storage();
    let estate = Uuid::from_bytes(h.estate_uuid);
    let capture_a = fixed_capture_row(
        "00000000-0000-4000-8000-0000000000A2",
        "00000000-0000-4000-8000-0000000000A1",
        T1_MS - 60_000,
        (3, 5, 9),
        101,
        estate,
    );
    let capture_b = fixed_capture_row(
        "00000000-0000-4000-8000-0000000000B2",
        "00000000-0000-4000-8000-0000000000B1",
        T1_MS,
        (6, 10, 12),
        202,
        estate,
    );
    storage
        .audit_log()
        .append_batch(vec![capture_a, capture_b])
        .expect("append the fixed captures");

    // Arm before the t1 request, so the t1 pass is the one that parks.
    let owner = coord.matrix_refresh_owner_for_test(&h).expect("refresh owner");
    let seams = owner.test_seams();
    seams.arm_park_next_pass();
    let (disposition, t1_ticket) = coord
        .request_matrix_refresh(&h, T1_MS, Default::default(), false)
        .expect("t1 refresh request");
    assert_eq!(disposition, MatrixRefreshDisposition::Queued, "the t1 request starts its own pass");
    assert!(seams.wait_parked(WATCHDOG), "the t1 pass must park before the explicit rebuild");

    // The releaser waits for one coalesced request, then releases the parked pass. The
    // rebuild blocks on the parked pass's ticket until that release.
    let (rebuilt, coalesced_before_release) = std::thread::scope(|scope| {
        let releaser = scope.spawn(|| {
            let coalesced = seams.wait_coalesced(1, WATCHDOG);
            seams.release_parked_pass();
            coalesced
        });
        let rebuilt = coord.rebuild_derived_accelerators(&h, T2_MS);
        (rebuilt, releaser.join().expect("releaser thread"))
    });
    assert!(
        coalesced_before_release,
        "the t2 request must coalesce onto the held t1 pass before the pass is released"
    );
    rebuilt.expect("explicit rebuild at t2 completes");
    assert!(
        Arc::ptr_eq(&owner, &coord.matrix_refresh_owner_for_test(&h).expect("refresh owner")),
        "the explicit rebuild joins the estate's one refresh owner"
    );

    // The t1 pass's own ticket yields the tier it computed at t1. These are the reference values.
    let at_t1 = t1_ticket
        .wait()
        .expect("t1 pass succeeds")
        .expect("t1 pass installs a tier");
    assert_eq!(at_t1.decayed_as_of_ms, T1_MS, "the reference pass is stamped with t1");

    // The tier the explicit rebuild leaves installed must be recomputed at t2.
    let installed = coord.matrix_tier(&h).expect("tier installed by the explicit rebuild");
    assert_eq!(
        installed.decayed_as_of_ms, T2_MS,
        "the installed tier is stamped with the explicit rebuild's own clock"
    );
    assert_decayed_by(
        "co-occurrence",
        &at_t1.co_occurrence_decayed,
        &installed.co_occurrence_decayed,
        0.5,
    );
    assert_decayed_by(
        "temporal",
        &at_t1.temporal_causality_decayed,
        &installed.temporal_causality_decayed,
        0.25,
    );
    // The installed tier holds exactly the hand-derived t2 multisets: twelve O cells and
    // twenty-eight T cells. The values are in `expected_co_occurrence_at_t2` and
    // `expected_temporal_at_t2`.
    assert_cell_multiset(
        "C multiset at t2",
        installed.co_occurrence_decayed.values().copied(),
        &expected_co_occurrence_at_t2(),
    );
    assert_cell_multiset(
        "T multiset at t2",
        installed.temporal_causality_decayed.values().copied(),
        &expected_temporal_at_t2(),
    );
}
