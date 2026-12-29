use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore as LocusDrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use neuron_kit::autonomic_governor::{AutonomicGovernor, GraphAnalyticsHandler};

pub(crate) const T0_SECS: u64 = 5_000_000;

pub(crate) fn make_coordinator_and_handle(
    owner: &str,
) -> (Arc<Mutex<EstateCoordinator>>, EstateHandle) {
    let store: Arc<dyn LocusDrawerStore> =
        Arc::new(InMemoryDrawerStore::new(0, None).expect("store"));
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new(owner), 0, 100)
        .expect("open");
    (Arc::new(Mutex::new(coord)), handle)
}

pub(crate) fn make_governor() -> (AutonomicGovernor, Arc<Mutex<EstateCoordinator>>, EstateHandle) {
    let (coord, handle) = make_coordinator_and_handle("graph-analytics-test");

    let mut gov = AutonomicGovernor::new_for_testing_with_pool(
        Arc::clone(&coord),
        handle.clone(),
        u64::MAX,
        None,
        u64::MAX,
        PathBuf::from("/dev/null"),
        PathBuf::from("/dev/null"),
    );
    gov.set_gc_sweep_cadence_ms(u64::MAX);
    gov.set_graph_centrality_cadence_ms(u64::MAX);
    gov.set_preference_cadence_ms(u64::MAX);
    (gov, coord, handle)
}

pub(crate) fn capture_drawer(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: &EstateHandle,
    content: &str,
    now_ms: i64,
) -> String {
    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("000"),
        "graph-analytics-test",
        "no-embedding",
    );
    coord.lock().expect("coordinator lock").capture(handle, frame, now_ms).expect("capture").id
}

pub(crate) fn recording_handler(sink: Arc<Mutex<Vec<SystemTime>>>) -> GraphAnalyticsHandler {
    Box::new(
        move |_coord: &Arc<Mutex<EstateCoordinator>>,
              _handle: &EstateHandle,
              now: SystemTime|
              -> Result<(), String> {
            sink.lock().expect("recorder lock").push(now);
            Ok(())
        },
    )
}
