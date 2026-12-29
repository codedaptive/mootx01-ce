// estate_maintenance_reader.rs
//
// Production adapter that implements `MaintenanceSubstrateReader` over a
// GeniusLocusKit estate handle. Performs its reads at use-time
// (not snapshot-at-construction) by calling into the GeniusLocusKit
// coordinator's public API surface.
//
// Scan fields are sourced as follows:
//
//   every live drawer   → forbidden_drawer_ids (invariant I-3, Cluster A, accepted
//                         included; predicate in `is_forbidden_combination.rs`)
//   active drawers      → aged_active (accepted drawers left out)
//   tombstoned drawers  → aged_tombstoned
//   learned references  → reference_drift   (real reads via coordinator)
//   current audit log   → audit             (real verify via coordinator)
//   active drawers      → node_invariant_rows (drawer id and parent node id;
//                         built in `node_invariant_rows.rs`)
//
// A failed coordinator read fails the scan: `scan` returns the
// `VerbDispatchError` and the daemon's cycle returns it unchanged.
//
// ── Bounded scan strategy ─────────────────────────────────────────────
// The drawer health scan (aged_active, aged_tombstoned, node_invariant_rows)
// is read through `coordinator.all_drawers_bounded`
// with a cap of the reader's `scan_cap` rows, which `new` sets to
// `MAINTENANCE_SCAN_CAP`. This keeps the scan cost O(cap) instead of
// O(estate) for large estates. The default cap is intentionally
// generous (512) to cover typical small-to-medium estates fully while
// bounding the worst case. The coordinator's `all_drawers_bounded` applies
// the LIMIT at the storage tier, so the I/O is O(cap), not O(estate)-then-
// truncate. B-10a: maintenance reads are INTERNAL — that path does not set
// trace_limit, so no recall-trace rows are written.
//
// Drawers are ordered by `(event_time, content, id)` ascending (the store's
// `all_drawers` order), so the bounded scan is deterministic: given the same
// estate state and `now_ms`, the same rows are scanned in the same order.
//
// Learned references are read unbounded via `coordinator.recall_learned_references`.
// The reference corpus is expected to be small (one entry per `learn` call)
// and is not capped separately. If the corpus grows large, add a cap here.
//
// The I-3 forbidden-combination scan and the QID-pending retry batch are the
// exceptions to the bounded scan: both are filtered from one full read of
// every drawer in the estate, so a row past the first `scan_cap` rows is
// reached.
//
// ── Reference drift (real reads) ──────────────────────────────────────
// `reference_drift` is populated from `coordinator.recall_learned_references`.
// Each non-tombstoned `LearnedReference`'s `drift_severity` operational-bitmap
// axis (bits 6–11, cookbook §2.4) is decoded and mapped to a drift fraction:
//
//   DriftSeverity::None     → 0.0
//   DriftSeverity::Minor    → 0.25
//   DriftSeverity::Major    → 0.50
//   DriftSeverity::Critical → 1.0
//
// The fraction is the input the maintenance daemon thresholds against
// `MaintenancePolicy.by_reference_drift_threshold` (default 0.25).
//
// ── Audit integrity input (real verify) ──────────────────────────────
// `audit` is populated from `coordinator.verify_audit_chain`, which replays
// the estate's LocusKit audit trail into a `UnifiedAuditLog` and runs
// `AuditChainVerifier::verify` (read-only — it does not mutate the
// coordinator's stored log). The report's `valid` / `first_broken_at_millis`
// become the `AuditVerdict` the daemon's audit-integrity monitor consumes
// (NEURONKIT_SPEC § 9 C-4). A clean chain yields `valid = true` and emits no
// audit proposal.
//
// ── Architecture note ────────────────────────────────────────────────
// Lives in NeuronKit because it implements `MaintenanceSubstrateReader`
// (declared in `maintenance_cycle/maintenance_substrate_reader.rs`) AND calls
// genius_locus_kit coordinator methods. NeuronKit already depends on both; genius_locus_kit does not
// depend on neuron_kit, so there is no circular dependency.
//
// B-1 compliance: all estate reads route through genius_locus_kit's
// EstateCoordinator surface — no direct locus_kit storage calls.
//
// Over 150 lines only because the inline test module stays in the root so test IDs hold (S-540); the code above the tests is 114 lines, not counting the 10 test-only import lines.

mod maintenance_scan_cap;
mod estate_maintenance_reader_impl;
mod maintenance_substrate_reader_for_estate_maintenance_reader;
mod audit_verdict_from_report;
mod age_seconds_since;
mod build_scan;
mod drift_fraction_for_severity;
mod node_invariant_rows;
mod is_forbidden_combination;
#[cfg(test)]
mod forbidden_scan_tests;

use genius_locus_kit::{EstateCoordinator, EstateHandle};

#[cfg(test)]
use genius_locus_kit::DrawerState;
#[cfg(test)]
use locus_kit::learned_reference::DriftSeverity;
#[cfg(test)]
use crate::maintenance_cycle::MaintenanceSubstrateReader;
#[cfg(test)]
use maintenance_scan_cap::MAINTENANCE_SCAN_CAP;
#[cfg(test)]
use drift_fraction_for_severity::drift_fraction_for_severity;

/// Demand-read production adapter for `MaintenanceSubstrateReader`.
///
/// Reads are performed at scan() call time through coordinator calls
/// rather than snapshotted at construction. This keeps the
/// construction cheap and the scan consistent with the estate's state
/// at the moment the daemon calls `scan()`.
///
/// Ages are reported in seconds, measured at the epoch-millisecond clock given
/// to `new`: from `filed_at` for active drawers, from `tombstoned_at` for
/// tombstoned ones.
pub struct EstateMaintenanceReader<'a> {
    coordinator: &'a EstateCoordinator,
    handle: &'a EstateHandle,
    now_ms: i64,
    /// Most drawers the bounded health scan reads. `new` sets
    /// `MAINTENANCE_SCAN_CAP`; crate tests set a small cap so an estate past
    /// the cap is a few rows, not hundreds.
    pub(crate) scan_cap: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::estate_types::OwnerCredentials;
    use locus_kit::frames::CaptureFrame;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::learned_reference::LearnedReference;
    use locus_kit::adjectives::AdjectiveSensitivity;

    // ── test helpers ─────────────────────────────────────────────────

    // Store-time fixtures are epoch-MILLISECONDS. `Drawer::filed_at` and
    // `Drawer::tombstoned_at` are epoch-ms, and production `expunge` callers
    // pass `now_millis`, so drawer fixtures use the same unit.
    pub(super) const FILED_AT_MS: i64 = 1_700_000_000_000;
    const NOW_MS: i64 = 1_700_086_400_000;
    const STORE_NOW_MS: i64 = FILED_AT_MS + 1_000;
    // Scan cap for the scan-cap tests (MR-8, MR-8b, MR-8c, MR-9). The bounded
    // scan runs the same code at any cap, so a small one keeps each estate
    // past the cap to a few rows. 8 keeps MR-8c's corrupt row (index 5)
    // inside the cap.
    pub(super) const TEST_SCAN_CAP: usize = 8;

    pub(super) fn capped_reader<'a>(coord: &'a EstateCoordinator, handle: &'a EstateHandle) -> EstateMaintenanceReader<'a> {
        EstateMaintenanceReader { scan_cap: TEST_SCAN_CAP, ..EstateMaintenanceReader::new(coord, handle, NOW_MS) }
    }

    /// The scan-cap tests run at TEST_SCAN_CAP, so this pins the production
    /// cap that `new` gives every reader the daemon builds.
    #[test]
    fn new_uses_maintenance_scan_cap() {
        let (coord, handle) = open_estate();
        let reader = EstateMaintenanceReader::new(&coord, &handle, NOW_MS);
        assert_eq!(reader.scan_cap, MAINTENANCE_SCAN_CAP);
    }

    /// Open a fresh in-memory estate through the GLK coordinator.
    fn open_estate() -> (EstateCoordinator, EstateHandle) {
        let (coord, handle, _store) = open_estate_with_store();
        (coord, handle)
    }

    /// Open a fresh in-memory estate and keep its store, so a test can write
    /// a row below the write gate with `set_adjective_bitmap_below_gate`.
    pub(super) fn open_estate_with_store() -> (EstateCoordinator, EstateHandle, Arc<dyn LocusDrawerStore>) {
        let store: Arc<dyn LocusDrawerStore> =
            Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
        let mut coord = EstateCoordinator::new();
        let handle = coord
            .open(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100)
            .expect("open");
        (coord, handle, store)
    }

    /// Overwrite one stored drawer's adjective bitmap below the write gate:
    /// the only way to hold a row the I-22 capture gate refuses. It lives in
    /// this `#[cfg(test)]` module because the NeuronKit boundary rules
    /// (no DrawerStore, no persistence_kit) leave such a module out and do
    /// not see a sibling test file as test code.
    pub(super) fn set_adjective_bitmap_below_gate(store: &Arc<dyn LocusDrawerStore>, id: &str, bitmap: i64) {
        use persistence_kit::predicate::StoragePredicate;
        use persistence_kit::types::{Column, TypedValue};
        let storage = store.storage().expect("in-memory store exposes its storage");
        let values = [("adjectiveBitmap".to_string(), TypedValue::Bitmap(bitmap))].into();
        let updated = storage
            .row_store()
            .update("drawers", values, &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string())))
            .expect("set adjective bitmap");
        assert_eq!(updated, 1, "exactly the one drawer row is updated");
    }

    /// Capture one drawer in the estate and return its id.
    fn capture_one(coord: &EstateCoordinator, handle: &EstateHandle, content: &str, filed_at: i64) -> String {
        let frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "room1",
            LatticeAnchor::udc("004"),
            "agent",
            "model-v1",
        );
        coord.capture(handle, frame, filed_at)
            .expect("capture")
            .id
    }

    /// Populate a scan fixture through the live estate's bulk-capture path.
    ///
    /// Test-only fixture builder: it reaches the estate below GeniusLocusKit
    /// through `estate_for`, which production NeuronKit code must not copy
    /// (the README's storage-boundary note). GLK's
    /// `EstateCoordinator::capture_batch` writes the same rows but adds
    /// per-drawer SSC work the maintenance scan does not read.
    pub(super) fn capture_scan_fixture(
        coord: &EstateCoordinator,
        handle: &EstateHandle,
        contents: impl IntoIterator<Item = String>,
    ) -> Vec<String> {
        // One LocusKit source transaction avoids per-drawer Merkle rollups and
        // GLK's SSC-fact extraction, which the maintenance scan does not read.
        // Per-frame capture dates preserve filing times and event-time ordering.
        let frames = contents
            .into_iter()
            .enumerate()
            .map(|(i, content)| {
                let mut frame = CaptureFrame::new(
                    content,
                    CaptureChannel::Typed,
                    "room1",
                    LatticeAnchor::udc("004"),
                    "agent",
                    "model-v1",
                );
                frame.capture_date = Some(FILED_AT_MS + i as i64);
                frame
            })
            .collect();
        coord.estate_for(handle)
            .expect("estate")
            .capture_batch(frames, FILED_AT_MS)
            .expect("batch capture")
            .into_iter()
            .map(|drawer| drawer.id)
            .collect()
    }

    // ── MR-1: empty estate returns empty scan ─────────────────────────

    #[test]
    fn mr1_empty_estate_returns_clean_scan() {
        let (coord, handle) = open_estate();
        let reader = EstateMaintenanceReader::new(&coord, &handle, NOW_MS);
        let scan = reader.scan().expect("maintenance scan");
        assert!(scan.aged_active.is_empty());
        assert!(scan.aged_tombstoned.is_empty());
        assert!(scan.reference_drift.is_empty());
        // The audit chain is verified every cycle: an empty estate has an
        // empty audit log, which is vacuously valid (no break).
        let audit = scan.audit.expect("audit verdict is present every cycle");
        assert!(audit.valid, "empty chain is valid");
        assert!(audit.first_broken_at_millis.is_none());
    }

    // ── MR-2b: an accepted drawer is left out of aged_active ─

    /// An accepted drawer past the decay window is untouched by the decay
    /// scan; an active one beside it is still scanned.
    #[test]
    fn mr2b_accepted_drawer_is_left_out_of_the_decay_scan() {
        let store = Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
        let mut coord = EstateCoordinator::new();
        let handle = coord
            .open(store.clone() as Arc<dyn LocusDrawerStore>, OwnerCredentials::new("owner"), 0, 100)
            .expect("open");
        let accepted = capture_one(&coord, &handle, "accepted memory", FILED_AT_MS);
        let active = capture_one(&coord, &handle, "active memory", FILED_AT_MS);
        // S-1: an accepted drawer needs trust canonical first.
        // Trust is adjective bits 18-23; canonical is raw 3 (cookbook §2.3).
        let adjective = store.get_drawer(&accepted).expect("read").expect("drawer").adjective_bitmap;
        store.mutate_adjective(&accepted, (adjective & !(63 << 18)) | (3 << 18), "owner", None, FILED_AT_MS + 1)
            .expect("canonical trust");
        store.mutate_state(&accepted, DrawerState::Accepted, substrate_types::row_state::RowVerb::Promote,
            "owner", None, FILED_AT_MS + 2).expect("accept");
        let reader = EstateMaintenanceReader::new(&coord, &handle, NOW_MS);
        let scan = reader.scan().expect("maintenance scan");
        let ids: Vec<&str> = scan.aged_active.iter().map(|row| row.id.as_str()).collect();
        assert_eq!(ids, vec![active.as_str()], "only the active drawer is scanned for decay");
    }

    // ── MR-2: active drawer appears in aged_active ────────────────────

    #[test]
    fn mr2_active_drawer_in_aged_active() {
        let (coord, handle) = open_estate();
        let _id = capture_one(&coord, &handle, "hello", FILED_AT_MS);
        let reader = EstateMaintenanceReader::new(&coord, &handle, FILED_AT_MS + 86_400_500);
        let scan = reader.scan().expect("maintenance scan");
        assert_eq!(scan.aged_active.len(), 1);
        assert_eq!(scan.aged_active[0].age_seconds, 86_400.5);
    }

    // ── MR-2c: active age keeps the sub-second fraction ──────────────

    #[test]
    fn mr2c_active_age_keeps_sub_second_precision() {
        let (coord, handle) = open_estate();
        capture_one(&coord, &handle, "half-second", 1_700_000_000_500);
        let scan = EstateMaintenanceReader::new(&coord, &handle, 1_700_000_100_000).scan().expect("maintenance scan");
        assert_eq!(scan.aged_active.len(), 1);
        assert_eq!(scan.aged_active[0].age_seconds, 99.5);
    }

    // ── MR-12: tombstoned age is measured from tombstoned_at, in seconds ─

    #[test]
    fn mr12_tombstoned_age_is_seconds_since_tombstone() {
        let (coord, handle) = open_estate();
        let id = capture_one(&coord, &handle, "to be erased", FILED_AT_MS - 100_000_000);
        coord
            .expunge(&handle, &id, "test", true, FILED_AT_MS, AdjectiveSensitivity::Secret, false)
            .expect("expunge");
        let scan = EstateMaintenanceReader::new(&coord, &handle, NOW_MS).scan().expect("maintenance scan");
        assert!(scan.aged_active.is_empty());
        assert_eq!(scan.aged_tombstoned.len(), 1);
        assert_eq!(scan.aged_tombstoned[0].age_seconds, 86_400.0);
    }

    // ── MR-12b: a tombstone stamped after `now` clamps to age 0 ──────

    #[test]
    fn mr12b_future_tombstone_age_clamps_to_zero() {
        let (coord, handle) = open_estate();
        let id = capture_one(&coord, &handle, "erased later", FILED_AT_MS);
        let future_tombstone_ms = NOW_MS + 86_400_000;
        coord
            .expunge(&handle, &id, "test", true, future_tombstone_ms, AdjectiveSensitivity::Secret, false)
            .expect("expunge");
        let scan = EstateMaintenanceReader::new(&coord, &handle, NOW_MS).scan().expect("maintenance scan");
        assert_eq!(scan.aged_tombstoned.len(), 1);
        assert_eq!(scan.aged_tombstoned[0].age_seconds, 0.0);
    }

    // ── MR-3: reference_drift returns empty when no references exist ──

    #[test]
    fn mr3_reference_drift_empty_for_estate_with_no_references() {
        let (coord, handle) = open_estate();
        // Capture a drawer but file no learned references.
        let _id = capture_one(&coord, &handle, "content", FILED_AT_MS);
        let reader = EstateMaintenanceReader::new(&coord, &handle, NOW_MS);
        let scan = reader.scan().expect("maintenance scan");
        assert!(
            scan.reference_drift.is_empty(),
            "no references in estate → reference_drift must be empty"
        );
    }

    // ── MR-4: reference_drift returns a row per non-tombstoned reference ─

    #[test]
    fn mr4_reference_drift_returns_row_per_non_tombstoned_reference() {
        let (_coord, _handle) = open_estate();

        // File a learned reference with Minor drift severity.
        // Minor drift raw value: bits 6-11 = 16 → operational_bitmap |= (16 << 6) = 1024.
        // (From learned_reference.rs: DriftSeverity::Minor raw = 16, at bits 6–11.)
        let store: Arc<dyn LocusDrawerStore> = {
            // The coordinator does not hand its store back, so this sub-test builds
            // a raw InMemoryDrawerStore and inserts the LearnedReference directly
            // via add_learned_reference (an internal test, not a production path).
            Arc::new(InMemoryDrawerStore::new(0, None).expect("store"))
        };
        let mut coord2 = EstateCoordinator::new();
        let handle2 = coord2
            .open(Arc::clone(&store), OwnerCredentials::new("owner2"), 0, 100)
            .expect("open");

        // Minor drift: DriftSeverity::Minor raw = 16, shift = 6 → operational_bitmap = 16 << 6 = 1024.
        let mut lr = LearnedReference::new(
            "lr-test-1".to_string(),
            "source-catalog-1".to_string(),
            "https://example.com/ref".to_string(),
            LatticeAnchor::udc("004"),
            "maintenance-test".to_string(),
            FILED_AT_MS,
        );
        lr.operational_bitmap = 16_i64 << 6; // DriftSeverity::Minor
        store.add_learned_reference(&lr).expect("add_learned_reference");

        let reader2 = EstateMaintenanceReader::new(&coord2, &handle2, NOW_MS);
        let scan = reader2.scan().expect("maintenance scan");

        assert_eq!(scan.reference_drift.len(), 1, "one reference → one DriftRow");
        assert_eq!(scan.reference_drift[0].key, "lr-test-1");
        assert!(
            (scan.reference_drift[0].drift_fraction - 0.25).abs() < 1e-6,
            "Minor drift severity → drift_fraction 0.25, got {}",
            scan.reference_drift[0].drift_fraction
        );
    }

    // ── MR-5: drift fraction mapping covers all four severity levels ──

    #[test]
    fn mr5_drift_fraction_mapping_all_severity_levels() {
        assert_eq!(drift_fraction_for_severity(DriftSeverity::None),     0.0);
        assert_eq!(drift_fraction_for_severity(DriftSeverity::Minor),    0.25);
        assert_eq!(drift_fraction_for_severity(DriftSeverity::Major),    0.50);
        assert_eq!(drift_fraction_for_severity(DriftSeverity::Critical), 1.0);
    }

    // ── MR-6: none-severity reference produces drift_fraction 0.0 ────

    #[test]
    fn mr6_none_severity_reference_produces_zero_drift() {
        let store: Arc<dyn LocusDrawerStore> =
            Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
        let mut coord = EstateCoordinator::new();
        let handle = coord
            .open(Arc::clone(&store), OwnerCredentials::new("owner3"), 0, 100)
            .expect("open");

        // Insert a reference with no drift severity (operational_bitmap = 0).
        let lr = LearnedReference::new(
            "lr-none-drift".to_string(),
            "source-2".to_string(),
            "https://example.com/none".to_string(),
            LatticeAnchor::udc("004"),
            "test".to_string(),
            FILED_AT_MS,
        );
        // operational_bitmap = 0 → DriftSeverity::None
        store.add_learned_reference(&lr).expect("add");

        let reader = EstateMaintenanceReader::new(&coord, &handle, NOW_MS);
        let scan = reader.scan().expect("maintenance scan");
        assert_eq!(scan.reference_drift.len(), 1);
        assert_eq!(scan.reference_drift[0].drift_fraction, 0.0,
            "None severity → drift_fraction 0.0");
    }

    // ── MR-7: critical-severity reference produces drift_fraction 1.0 ──

    #[test]
    fn mr7_critical_severity_reference_produces_max_drift() {
        let store: Arc<dyn LocusDrawerStore> =
            Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
        let mut coord = EstateCoordinator::new();
        let handle = coord
            .open(Arc::clone(&store), OwnerCredentials::new("owner4"), 0, 100)
            .expect("open");

        // Critical drift: DriftSeverity::Critical raw = 48, shift = 6 → operational_bitmap = 48 << 6.
        let mut lr = LearnedReference::new(
            "lr-critical".to_string(),
            "source-3".to_string(),
            "https://example.com/critical".to_string(),
            LatticeAnchor::udc("004"),
            "test".to_string(),
            FILED_AT_MS,
        );
        lr.operational_bitmap = 48_i64 << 6; // DriftSeverity::Critical
        store.add_learned_reference(&lr).expect("add");

        let reader = EstateMaintenanceReader::new(&coord, &handle, NOW_MS);
        let scan = reader.scan().expect("maintenance scan");
        assert_eq!(scan.reference_drift.len(), 1);
        assert_eq!(scan.reference_drift[0].drift_fraction, 1.0,
            "Critical severity → drift_fraction 1.0");
    }

    // ── MR-8: bounded scan — estate larger than cap reads exactly cap rows ─

    #[test]
    fn mr8_bounded_scan_reads_at_most_maintenance_scan_cap() {
        let (coord, handle) = open_estate();

        // Capture TEST_SCAN_CAP + 10 drawers.
        let n = TEST_SCAN_CAP + 10;
        capture_scan_fixture(&coord, &handle, (0..n).map(|i| format!("content-{i}")));

        let reader = capped_reader(&coord, &handle);
        let scan = reader.scan().expect("maintenance scan");

        // The scan must read at most the reader's TEST_SCAN_CAP rows — not the
        // full estate — because the bounded coordinator call limits the fetch.
        assert!(
            scan.aged_active.len() <= TEST_SCAN_CAP,
            "bounded scan must read at most {} rows, got {}",
            TEST_SCAN_CAP,
            scan.aged_active.len()
        );
        // The bounded scan must have read exactly TEST_SCAN_CAP rows
        // (all are active, so aged_active.len() == rows read).
        assert_eq!(
            scan.aged_active.len(),
            TEST_SCAN_CAP,
            "bounded scan must read exactly {} rows from an estate of {}",
            TEST_SCAN_CAP,
            n
        );
    }

    // ── MR-8b: the qid retry batch reaches past the bounded health scan ─
    //
    // An estate larger than the reader's TEST_SCAN_CAP with one qid-pending
    // drawer filed last, so it sorts after the last capped row in
    // (eventTime, content, id) order. The retry batch must still carry it, as
    // it is drawn from the full corpus.

    #[test]
    fn mr8b_qid_retry_reaches_pending_drawer_past_scan_cap() {
        let store: Arc<dyn LocusDrawerStore> =
            Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
        let mut coord = EstateCoordinator::new();
        let handle = coord
            .open(store.clone(), OwnerCredentials::new("owner"), 0, 100)
            .expect("open");
        let n = TEST_SCAN_CAP + 10;
        // Zero-padded so content order agrees with filing order whichever
        // key decides.
        let ids = capture_scan_fixture(&coord, &handle, (0..n).map(|i| format!("content-{i:04}")));
        let last_id = ids[n - 1].clone();
        // Enrichment status lives in provenance bits 36-41; 1 is qid_pending.
        let drawer = store.get_drawer(&last_id).expect("read").expect("drawer");
        let pending = (drawer.provenance & !(0x3F_i64 << 36)) | (1_i64 << 36);
        store
            .mutate_provenance(&last_id, pending, "test", None, STORE_NOW_MS)
            .expect("mark qid pending");

        let scan = capped_reader(&coord, &handle).scan().expect("maintenance scan");
        // The health scan stays bounded; only the retry batch reaches further.
        assert_eq!(scan.aged_active.len(), TEST_SCAN_CAP);
        let batch: Vec<&str> = scan.qid_pending_drawers.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(batch, vec![last_id.as_str()], "the pending drawer past the scan cap is retried");
    }

    // ── MR-8c: a corrupt row inside the scan cap neither stops nor joins the batch ─
    //
    // An estate larger than the reader's TEST_SCAN_CAP with a qid-pending
    // drawer at row 6 (inside the cap) whose lineageID is then overwritten
    // with text that is not a UUID, so the row cannot be decoded, and a second
    // qid-pending drawer filed last, after the last capped row. The full read
    // skips the corrupt row, so the batch is the last drawer alone: the
    // corrupt row does not abort the scan and is not retried as pending.

    #[test]
    fn mr8c_qid_retry_skips_corrupt_row_inside_scan_cap() {
        use persistence_kit::predicate::StoragePredicate;
        use persistence_kit::types::{Column, TypedValue};

        let store: Arc<dyn LocusDrawerStore> =
            Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
        let mut coord = EstateCoordinator::new();
        let handle = coord
            .open(store.clone(), OwnerCredentials::new("owner"), 0, 100)
            .expect("open");
        let n = TEST_SCAN_CAP + 10;
        // Zero-padded so content order agrees with filing order whichever
        // key decides.
        let ids = capture_scan_fixture(&coord, &handle, (0..n).map(|i| format!("content-{i:04}")));
        let corrupt_id = ids[5].clone();
        let last_id = ids[n - 1].clone();

        // Enrichment status lives in provenance bits 36-41; 1 is qid_pending.
        // Both drawers are marked pending, so the corrupt one would be in the
        // batch if the read decoded it.
        for id in [&corrupt_id, &last_id] {
            let drawer = store.get_drawer(id).expect("read").expect("drawer");
            let pending = (drawer.provenance & !(0x3F_i64 << 36)) | (1_i64 << 36);
            store
                .mutate_provenance(id, pending, "test", None, STORE_NOW_MS)
                .expect("mark qid pending");
        }

        // Overwrite the stored lineageID below the kit's codec. Non-empty text
        // that is not a UUID is CorruptStoredValue in `drawer_from_row`, which
        // the corpus scans skip.
        let storage = store.storage().expect("in-memory store exposes its storage");
        let mut values = std::collections::BTreeMap::new();
        values.insert("lineageID".to_string(), TypedValue::Text("not-a-uuid".to_string()));
        let updated = storage
            .row_store()
            .update(
                "drawers",
                values,
                &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(corrupt_id.clone())),
            )
            .expect("corrupt the row");
        assert_eq!(updated, 1, "exactly the one drawer row is corrupted");
        // The corruption took: the full read no longer returns the row.
        let all = coord.all_drawers(&handle).expect("full read");
        assert_eq!(all.len(), n - 1, "the full read skips the corrupt row and keeps the rest");
        assert!(all.iter().all(|d| d.id != corrupt_id));

        let scan = capped_reader(&coord, &handle).scan().expect("maintenance scan");
        let batch: Vec<&str> = scan.qid_pending_drawers.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(
            batch,
            vec![last_id.as_str()],
            "the pending drawer past the scan cap is retried and the corrupt pending row is not"
        );
    }

    // ── MR-9: bounded scan is deterministic (same now → same rows) ───

    #[test]
    fn mr9_bounded_scan_is_deterministic() {
        let (coord, handle) = open_estate();
        let n = TEST_SCAN_CAP + 5;
        capture_scan_fixture(&coord, &handle, (0..n).map(|i| format!("c{i}")));

        let scan_a = capped_reader(&coord, &handle).scan().expect("maintenance scan");
        let scan_b = capped_reader(&coord, &handle).scan().expect("maintenance scan");

        // Both runs over the same estate with the same now must produce the
        // same aged_active row ids in the same order.
        let ids_a: Vec<&str> = scan_a.aged_active.iter().map(|r| r.id.as_str()).collect();
        let ids_b: Vec<&str> = scan_b.aged_active.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids_a, ids_b, "bounded scan must be deterministic");
    }

    // ── MR-11: audit verdict is produced every cycle ─────────────────

    #[test]
    fn mr11_audit_verdict_present_and_valid() {
        let (coord, handle) = open_estate();
        capture_one(&coord, &handle, "content", FILED_AT_MS);
        let reader = EstateMaintenanceReader::new(&coord, &handle, NOW_MS);
        let scan = reader.scan().expect("maintenance scan");
        let audit = scan.audit.expect("audit verdict produced every cycle");
        assert!(audit.valid, "a captured drawer's chain is intact");
        assert!(audit.first_broken_at_millis.is_none());
    }
}
