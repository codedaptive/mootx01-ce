use std::sync::Arc;

use cognition_kit::connected_recall::{
    run_connected_recall, ConnectedMatch, CONNECTED_DEFAULT_STEPS,
};
use cognition_kit::{RecipeRunError, SubstrateError};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;

mod walk_only_fixture;

pub(super) use walk_only_fixture::walk_only_fixture;

/// Fixed clock in epoch milliseconds for estate open and drawer captures.
pub(super) const NOW: i64 = 1_700_000_000_000;

/// The clock every recall in these tests runs at, later than every capture.
pub(super) const RECALL_NOW: i64 = NOW + 1_000;

/// Result limit passed to connected recall. The fixtures hold fewer drawers
/// than this, so the limit never truncates a result.
pub(super) const LIMIT: usize = 10;

/// Wing shared by every drawer and tunnel in these tests.
pub(super) const WING: &str = "w";

/// Filler drawers filed between the walk target and the anchor. The coarse
/// anchor grab takes the newest `max(LIMIT, 20)` drawers by event time, so 19
/// fillers and the anchor put the walk target, filed first, outside it.
pub(super) const FILLERS: usize = 19;

/// A lineage value that is not UUID text. `drawer_from_row` refuses it with
/// `CorruptStoredValue { column: "lineageID", .. }` when the row is hydrated.
pub(super) const CORRUPT_LINEAGE: &str = "NOT-A-UUID";

/// One open test estate. `storage` is the backing store, kept so a test can
/// overwrite a stored column directly.
pub(super) struct Estate {
    pub(super) coord: EstateCoordinator,
    pub(super) handle: EstateHandle,
    pub(super) store: Arc<dyn DrawerStore>,
    pub(super) storage: Arc<InMemoryStorage>,
}

/// Opens an empty in-memory estate over a backing store the test keeps.
pub(super) fn open_estate() -> Estate {
    let mut coord = EstateCoordinator::new();
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::from_u128(0xE57A7E)));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    Estate { coord, handle, store, storage }
}

/// Files `content` into `room` of wing `WING` at event instant `at` with the
/// given adjective sensitivity, through the coordinator.
pub(super) fn capture_at(
    estate: &Estate,
    at: i64,
    room: &str,
    content: &str,
    sensitivity: AdjectiveSensitivity,
) -> Drawer {
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("94"),
        "alice",
        "test-v1",
    );
    frame.wing = Some(WING.to_string());
    frame.sensitivity = sensitivity;
    estate.coord.capture(&estate.handle, frame, at).unwrap()
}

/// Runs connected recall over wing `WING` with `filter`, returning the raw
/// result so a test can assert on the error.
pub(super) fn connected(estate: &Estate, filter: Filter) -> Result<Vec<ConnectedMatch>, RecipeRunError> {
    run_connected_recall(
        &estate.coord,
        &estate.handle,
        "ledger reconciliation",
        WING,
        filter,
        LIMIT,
        CONNECTED_DEFAULT_STEPS,
        RECALL_NOW,
    )
}

/// A full-hydration frame with one caller filter, newest first.
pub(super) fn full_frame(filter: Filter, limit: usize) -> RecallFrame {
    let mut frame = RecallFrame::new(vec![filter]);
    frame.hydration_level = HydrationLevel::Full;
    frame.ordering = Ordering::ByEventTimeDesc;
    frame.limit = Some(limit);
    frame
}

/// Returns the substrate error of `result`, or panics naming what came back.
pub(super) fn substrate_error<T: std::fmt::Debug>(result: Result<T, RecipeRunError>) -> SubstrateError {
    match result {
        Err(RecipeRunError::Substrate(e)) => e,
        other => panic!("expected Err(RecipeRunError::Substrate(..)); got {other:?}"),
    }
}
