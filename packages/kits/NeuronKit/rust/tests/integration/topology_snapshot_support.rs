use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use neuron_kit::autonomic_governor::AutonomicGovernor;
use neuron_kit::governor_topology_sink::GovernorTopologySink;
use persistence_kit::inmemory::InMemoryStorage;
use serde_json::Value;

pub(super) const NOW: u64 = 1_700_000_000;
type Writes = Arc<Mutex<Vec<(String, String)>>>;

pub(super) struct Sink(pub(super) Writes);
impl GovernorTopologySink for Sink {
    fn write_topology_snapshot(&self, _: &str, _: f64, payload: &str, fingerprint: &str) -> Result<(), String> {
        self.0.lock().unwrap().push((payload.into(), fingerprint.into()));
        Ok(())
    }
    fn load_topology_fingerprint(&self, _: &str) -> Option<String> {
        self.0.lock().unwrap().last().map(|(_, fingerprint)| fingerprint.clone())
    }
    fn load_topology_snapshot(&self, _: &str) -> Option<String> {
        self.0.lock().unwrap().last().map(|(payload, _)| payload.clone())
    }
    fn is_monitoring_enabled(&self) -> bool { true }
}

pub(super) struct Fixture {
    pub(super) coord: Arc<Mutex<EstateCoordinator>>,
    pub(super) handle: EstateHandle,
    pub(super) store: Arc<dyn DrawerStore>,
    pub(super) storage: Arc<InMemoryStorage>,
    pub(super) writes: Writes,
    pub(super) governor: AutonomicGovernor,
}
impl Fixture {
    pub(super) fn new() -> Self {
        let storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), 0, None).unwrap());
        let mut coord = EstateCoordinator::new();
        let handle = coord.open_with_federation(Arc::clone(&store), OwnerCredentials::new("topology-integration"), 0, 100, true).unwrap();
        let coord = Arc::new(Mutex::new(coord));
        let writes = Arc::new(Mutex::new(Vec::new()));
        let pool = std::env::temp_dir().join(format!("topology-test-{}", uuid::Uuid::new_v4()));
        let mut governor = AutonomicGovernor::new_for_testing_with_pool(
            Arc::clone(&coord), handle, 0, Some(Box::new(Sink(Arc::clone(&writes)))),
            u64::MAX, pool.join("pool"), pool.join("table"),
        ).with_clock(Arc::new(|| UNIX_EPOCH + Duration::from_secs(NOW)));
        governor.set_topology_window_ms(0);
        Self { coord, handle, store, storage, writes, governor }
    }
    pub(super) fn capture(&self, wing: &str, room: &str, content: &str, sensitivity: AdjectiveSensitivity) -> Drawer {
        let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, room, LatticeAnchor::udc("001"), "test", "test-v1");
        frame.wing = Some(wing.into());
        frame.sensitivity = sensitivity;
        self.coord.lock().unwrap().capture(&self.handle, frame, (NOW * 1000) as i64).unwrap()
    }
    pub(super) fn tick(&mut self, offset: u64) -> Value {
        self.governor.tick(UNIX_EPOCH + Duration::from_secs(NOW + offset));
        serde_json::from_str(&self.writes.lock().unwrap().last().unwrap().0).unwrap()
    }
}
