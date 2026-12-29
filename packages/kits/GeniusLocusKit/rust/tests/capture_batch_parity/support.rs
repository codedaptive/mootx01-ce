//! Shared setup for the `capture_batch` parity suites: the estate opener, the
//! capture frame, and the pending-predecessor fixture of the refused-batch tests.
//! Just past 150 lines: the refused-batch fixture is setup, so it lives here
//! rather than in the refusal test file.

use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::adjectives::State;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000;

// MARK: - Helpers

pub(super) fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    (coord, handle)
}

pub(super) fn frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "capture-batch-tests",
        // "000" unclassified sentinel — one-door classification classifies
        // non-empty content on the way through capture_batch.
        LatticeAnchor::udc("000"),
        "capture-batch-tests",
        "test-model-v1",
    )
}

// -----------------------------------------------------------------------
// captureBatch refusal: typed error and writes-nothing
// -----------------------------------------------------------------------

/// Wing and room shared by the predecessor and every batch frame in the refused-batch
/// tests. LocusKit creates wing and room nodes on demand before the batch transaction
/// opens, so a frame in a new room would leave a node behind and break writes-nothing.
const REFUSED_BATCH_WING: &str = "refused-batch-wing";
const REFUSED_BATCH_ROOM: &str = "refused-batch-room";

/// Frame for the refused-batch tests: the shared wing and room, an explicit UDC `004`
/// (so the unclassified-sentinel pass leaves it alone), and the given lineage.
pub(super) fn refused_batch_frame(content: &str, lineage: Option<Uuid>) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        REFUSED_BATCH_ROOM,
        LatticeAnchor::udc("004"),
        "capture-batch-tests",
        "test-model-v1",
    );
    f.wing = Some(REFUSED_BATCH_WING.to_string());
    f.lineage_id = lineage;
    f
}

/// Opens an estate on a storage the test holds, so the test can write a stored drawer's
/// bitmaps through `row_store()`. Same shape as `open_sweep_estate` in
/// `declared_state_liveness_sweep/support.rs`.
fn open_on_held_storage() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let shared: Arc<dyn Storage> = storage.clone();
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(storage, NOW, None).expect("drawer store"),
    );
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    (coord, handle, shared)
}

/// Writes a stored drawer's adjective bitmap with state raw `Pending` in the low six
/// bits and the upper bits kept. Same write as `set_state` in LocusKit's
/// `cascade_rollback_tests.rs`.
fn make_pending(storage: &Arc<dyn Storage>, drawer: &Drawer) {
    storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([(
                "adjectiveBitmap".to_string(),
                TypedValue::Bitmap((drawer.adjective_bitmap & !63) | State::Pending.raw_value()),
            )]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(drawer.id.clone())),
        )
        .expect("make predecessor pending");
}

/// Captures the predecessor `old` in a fresh lineage and makes it pending. Reads it back
/// and asserts the state, so a refusal seen below comes from the gate and not from a
/// predecessor that never became pending.
pub(super) fn pending_predecessor() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>, Drawer) {
    let (coord, handle, storage) = open_on_held_storage();
    let old = coord
        .capture(&handle, refused_batch_frame("pending predecessor", Some(Uuid::new_v4())), NOW)
        .expect("capture predecessor");
    make_pending(&storage, &old);
    let stored = coord
        .all_drawers(&handle)
        .expect("all_drawers")
        .into_iter()
        .find(|d| d.id == old.id)
        .expect("predecessor is stored");
    assert_eq!(
        stored.adjective_bitmap & 63,
        State::Pending.raw_value(),
        "fixture: the predecessor must read back as pending before the batch"
    );
    (coord, handle, storage, old)
}

/// The refused batch: an earlier frame in a fresh lineage, then a successor that names
/// the pending predecessor's lineage. The state gate refuses the successor's supersede.
pub(super) fn refused_batch(old: &Drawer) -> Vec<CaptureFrame> {
    vec![
        refused_batch_frame("earlier item", None),
        refused_batch_frame("pending successor", Some(old.lineage_id)),
    ]
}

/// Drawer rows as (id, adjective bitmap, operational bitmap), sorted by id. Includes
/// tombstoned rows, since `all_drawers` returns them.
pub(super) fn drawer_bitmap_snapshot(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<(String, i64, i64)> {
    let mut rows: Vec<(String, i64, i64)> = coord
        .all_drawers(handle)
        .expect("all_drawers")
        .into_iter()
        .map(|d| (d.id, d.adjective_bitmap, d.operational_bitmap))
        .collect();
    rows.sort();
    rows
}

/// The estate audit trail in HLC order, one Debug line per event. The limit is far above
/// the few events this fixture writes. `AuditEvent` derives no `PartialEq`, so the
/// snapshot compares Debug text.
pub(super) fn audit_snapshot(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    coord
        .audit_events(handle, None, 10_000)
        .expect("audit_events")
        .iter()
        .map(|e| format!("{e:?}"))
        .collect()
}
