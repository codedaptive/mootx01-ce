use std::sync::{Arc, Mutex};

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{adjectives::AdjectiveExportability, drawer::Drawer, drawer_operational::CaptureChannel, drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore, estate_types::{LatticeAnchor, OwnerCredentials}, frames::CaptureFrame};
use uuid::Uuid;
use vault_kit::{test_seams::{service_over, MemoryVault}, DrawerMapping, ResidentClock, VaultResidentConfig, VaultResidentService};

pub const NOW: i64 = 1_700_000_000_000;
pub const GATE_PATH: &str = "gate/conflicts/conflict-gate-note.md";
pub const ORIGINAL: &str = "# Conflict gate note\nEstate original body.";

pub fn gate_note(lineage: Uuid, labels: &str, body: &str) -> String {
    format!("---\nmoot_id: {lineage}\nwing: gate\nroom: conflicts\n{labels}---\n# Conflict gate note\n{body}")
}

pub fn seeded_gate(fixture: &ResidentFixture, vault: &MemoryVault) -> Uuid {
    let drawer = fixture.capture(ORIGINAL, None, AdjectiveExportability::Public, NOW - 2_000);
    vault.put(GATE_PATH, &gate_note(drawer.lineage_id, "", "Estate original body."));
    fixture.service.start().unwrap();
    drawer.lineage_id
}

pub struct ResidentFixture {
    pub coordinator: Arc<Mutex<EstateCoordinator>>,
    pub handle: EstateHandle,
    pub service: VaultResidentService,
}

impl ResidentFixture {
    pub fn new(vault: &MemoryVault) -> Self {
        let mut coordinator = EstateCoordinator::new();
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
        let handle = coordinator.open(store, OwnerCredentials::new("resident-test"), 0, 100).unwrap();
        let coordinator = Arc::new(Mutex::new(coordinator));
        let clock: ResidentClock = Arc::new(|| NOW);
        let service = service_over(vault, Arc::clone(&coordinator), handle,
            VaultResidentConfig { poll_interval_seconds: 3600, estate_poll_seconds: 3600 }, clock);
        Self { coordinator, handle, service }
    }

    pub fn capture(&self, content: &str, lineage: Option<Uuid>, exportability: AdjectiveExportability, now: i64) -> Drawer {
        let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, "conflicts", LatticeAnchor::udc("000"), "conflict-gate", "test-v1");
        frame.wing = Some("gate".into());
        frame.lineage_id = lineage;
        frame.exportability = exportability;
        self.coordinator.lock().unwrap().capture(&self.handle, frame, now).unwrap()
    }

    pub fn lineage_contents(&self, lineage: Uuid) -> Vec<String> {
        self.coordinator.lock().unwrap()
            .drawers_carrying_lineages(&self.handle, &[lineage])
            .unwrap().into_iter().map(|drawer| drawer.content).collect()
    }

    pub fn believed(&self, lineage: Uuid) -> Vec<String> {
        self.coordinator.lock().unwrap()
            .drawers_carrying_lineages(&self.handle, &[lineage])
            .unwrap().into_iter().filter(|drawer| drawer.is_currently_believed())
            .map(|drawer| drawer.content).collect()
    }

    pub fn contents(&self, key: &str) -> Vec<String> {
        self.coordinator.lock().unwrap()
            .drawers_carrying_lineages(&self.handle, &[DrawerMapping::lineage_id(key)])
            .unwrap().into_iter().map(|drawer| drawer.content).collect()
    }
}
