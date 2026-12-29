use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::{
    adjectives::AdjectiveSensitivity, drawer::Drawer, drawer_operational::CaptureChannel,
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials}, frames::CaptureFrame,
};

pub const NOW: i64 = 1_700_000_000;
pub const NOW_F64: f64 = 1_700_000_000.0;

pub fn open() -> (EstateCoordinator, EstateHandle) {
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open_with_federation(store, OwnerCredentials::new("source"), 0, 100, true).unwrap();
    (coordinator, handle)
}

pub fn open_requester(coordinator: &mut EstateCoordinator) -> EstateHandle {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    coordinator.open(store, OwnerCredentials::new("requester"), 0, 100).unwrap()
}

pub fn capture(coordinator: &EstateCoordinator, handle: &EstateHandle, wing: &str, room: &str, text: &str, sensitivity: AdjectiveSensitivity) -> Drawer {
    let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, room, LatticeAnchor::udc("001"), "node-tree-tests", "test-v1");
    frame.wing = Some(wing.into());
    frame.sensitivity = sensitivity;
    coordinator.capture(handle, frame, NOW).unwrap()
}

pub fn rebin(coordinator: &EstateCoordinator, handle: &EstateHandle, wing: &str, room: &str) {
    coordinator.estate_for(handle).unwrap().rebin_room(wing, room, NOW).unwrap();
}

pub fn current(coordinator: &EstateCoordinator, handle: &EstateHandle, drawer: &Drawer) -> Drawer {
    coordinator.get_drawers(handle, &[&drawer.id]).unwrap().into_iter().next().unwrap()
}
