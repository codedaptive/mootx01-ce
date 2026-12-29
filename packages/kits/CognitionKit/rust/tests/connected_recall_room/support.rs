//! Setup for the room display-name tests: the clocks, the estate and the capture, link and recall helpers.

use std::sync::Arc;

use cognition_kit::connected_recall::{
    run_connected_recall, ConnectedMatch, CONNECTED_DEFAULT_STEPS,
};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::Filter;
use locus_kit::frames::CaptureFrame;
use locus_kit::tunnel::Tunnel;
use uuid::Uuid;

/// Fixed clock in epoch milliseconds. Estate open and drawer captures read
/// this value, and recall runs at `RECALL_NOW`, so no test depends on the wall
/// clock.
pub(super) const NOW: i64 = 1_700_000_000_000;

/// The clock every recall in these tests runs at. It is later than every capture
/// instant, so no fixture drawer is in the future of the recall.
const RECALL_NOW: i64 = NOW + 1_000;

/// Result limit passed to the recipe. The fixtures hold fewer drawers than
/// this, so the limit never truncates a result.
const LIMIT: usize = 10;

/// Wing shared by every drawer and tunnel in these tests.
const WING: &str = "w";

/// Filler drawers filed between the walk target and the anchor. The coarse
/// anchor grab takes the newest `max(LIMIT, 20)` drawers by event time
/// (`src/connected_recall/run_connected_recall.rs`, `pool`), so the walk target must fall outside that
/// window. With the target filed first, 19 fillers and the anchor make 20
/// newer drawers, and the target is the 21st, outside the grab.
const FILLERS: usize = 19;

/// One open test estate: the coordinator and its handle, and the drawer store,
/// which tests use for tunnel writes and direct drawer adds.
pub(super) struct Estate {
    coord: EstateCoordinator,
    handle: EstateHandle,
    pub(super) store: Arc<dyn DrawerStore>,
}

/// Opens an empty in-memory estate, as `src/precise_recall/support.rs` does.
pub(super) fn open_estate() -> Estate {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(Arc::clone(&store), OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    Estate { coord, handle, store }
}

/// Files `content` into `room` of wing `WING` at event instant `at`, through
/// the coordinator. The capture creates the room node, so the drawer's parent
/// node id resolves to a display name equal to `room`.
pub(super) fn capture_at(estate: &Estate, at: i64, room: &str, content: &str) -> Drawer {
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("94"),
        "alice",
        "test-v1",
    );
    frame.wing = Some(WING.to_string());
    estate.coord.capture(&estate.handle, frame, at).unwrap()
}

/// Files the walk-only fixture's newer side: `FILLERS` drawers in room
/// "daybook", then the anchor in room "ledger", at instants after the walk
/// target. Returns the anchor. The anchor is the newest drawer, so it is the
/// first anchor and the walk seed.
pub(super) fn file_newer_side(estate: &Estate) -> Drawer {
    for i in 0..FILLERS {
        capture_at(
            estate,
            NOW + 1 + i as i64,
            "daybook",
            &format!("daybook entry number {i} about the weekly errands"),
        );
    }
    capture_at(
        estate,
        NOW + 1 + FILLERS as i64,
        "ledger",
        "ledger reconciliation closed the March batch",
    )
}

/// Writes one tunnel between `source` (in `source_room`) and `target` (in
/// `target_room`), both in wing `WING`. `tunnel_no` makes the tunnel id
/// deterministic.
pub(super) fn link(estate: &Estate, tunnel_no: u128, source: &Drawer, source_room: &str, target: &Drawer, target_room: &str) {
    let mut tunnel = Tunnel::new(
        Uuid::from_u128(tunnel_no).to_string(),
        WING.to_string(),
        source_room.to_string(),
        WING.to_string(),
        target_room.to_string(),
        "bridge".to_string(),
        "alice".to_string(),
        NOW,
    );
    tunnel.source_drawer_id = Some(source.id.clone());
    tunnel.target_drawer_id = Some(target.id.clone());
    estate.store.add_tunnel(&tunnel).unwrap();
}

/// Runs connected recall over wing `WING` with the recipe's default walk length
/// and the shared recall clock.
pub(super) fn recall(estate: &Estate, query: &str) -> Vec<ConnectedMatch> {
    run_connected_recall(
        &estate.coord,
        &estate.handle,
        query,
        WING,
        Filter::Unconfirmed,
        LIMIT,
        CONNECTED_DEFAULT_STEPS,
        RECALL_NOW,
    )
    .unwrap()
}

/// Returns the match for drawer `id`, or panics with the full result set so a
/// failure shows every row the recipe returned.
pub(super) fn find<'a>(matches: &'a [ConnectedMatch], id: &str) -> &'a ConnectedMatch {
    matches
        .iter()
        .find(|m| m.id == id)
        .unwrap_or_else(|| panic!("drawer {id} must be returned; got {matches:?}"))
}
