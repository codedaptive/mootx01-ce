//! Shared estate, capture and queue setup for the dispatcher force tests.

use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use queuekit::{PersistenceKitBackend, QueueBackend, QueueKit};
use substrate_types::hlc::HLCGenerator;
use uuid::Uuid;

// Epoch-seconds for the coordinator's `capture` and verb calls. The
// coordinator expects seconds (locus_kit stores ISO8601 TEXT).
pub(super) const NOW_SEC: i64 = 1_700_000_000;

// Nanosecond base for the scheduler's tick/register calls. The
// scheduler uses nanoseconds throughout (matching scheduler_parity/support.rs
// which uses 1_700_000_000_000_000_000 = NOW_SEC * 1e9).
pub(super) const NOW_NS: i64 = 1_700_000_000_000_000_000;

// ── Shared helpers ─────────────────────────────────────────────────

/// Open a single estate and return both the coordinator (wrapped in
/// Arc<Mutex> for the dispatcher) and the raw handle. The
/// Arc<Mutex> is required by CoordinatorDispatcher so the same
/// coordinator instance services both the test assertions and the
/// scheduler-driven emissions.
pub(super) fn open_estate_shared() -> (Arc<Mutex<EstateCoordinator>>, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_SEC, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .expect("estate open");
    (Arc::new(Mutex::new(coord)), handle)
}

/// File a proposal/association target and return its row ID. These dispatcher
/// assertions need no SSC facts or wing lexicon, so setup uses LocusKit capture.
/// The lock keeps the coordinator owned by the test between scheduler ticks.
pub(super) fn capture_one(coord: &Arc<Mutex<EstateCoordinator>>, handle: &genius_locus_kit::handle::EstateHandle, content: &str) -> String {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("0"),
        "test-agent",
        "test-embed-v1",
    );
    coord
        .lock()
        .expect("lock")
        .estate_for(handle)
        .expect("estate")
        .capture(frame, NOW_SEC)
        .expect("capture")
        .id
        .clone()
}

/// Build the `EstateHandleID` string the scheduler uses to identify
/// the estate. CoordinatorDispatcher compares this against its stored
/// handle UUID.
pub(super) fn handle_id(handle: &genius_locus_kit::handle::EstateHandle) -> String {
    Uuid::from_bytes(handle.estate_uuid).to_string()
}

/// Build a transient in-memory signals queue for tests that do not need crash
/// durability. Unique store UUID per call so concurrent tests do not share state.
pub(super) fn inmem_signals_queue() -> (QueueKit<Box<dyn QueueBackend>>, HLCGenerator) {
    let storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    PersistenceKitBackend::open_schema(storage.as_ref())
        .expect("InMemoryStorage open_schema cannot fail");
    let backend = PersistenceKitBackend::new(storage);
    let queue: QueueKit<Box<dyn QueueBackend>> =
        QueueKit::new(Box::new(backend) as Box<dyn QueueBackend>);
    (queue, HLCGenerator::new(1))
}
