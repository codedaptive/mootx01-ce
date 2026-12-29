use std::sync::Arc;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::recall_trace_item::RecallTraceItem;

pub(super) const NOW_SECONDS: i64 = 1_700_000_000;
pub(super) const NOW_MILLIS: i64 = 1_700_000_000_000;

pub(super) struct DreamStateEstate {
    pub coordinator: EstateCoordinator,
    pub handle: EstateHandle,
    pub store: Arc<dyn DrawerStore>,
}

impl DreamStateEstate {
    pub fn open() -> Self {
        Self::open_over(Arc::new(InMemoryDrawerStore::new(0, None).expect("store")))
    }

    /// Open the estate over `store`, so a wrapping store observes GLK's writes.
    pub fn open_over(store: Arc<dyn DrawerStore>) -> Self {
        let mut coordinator = EstateCoordinator::new();
        let handle = coordinator.open(Arc::clone(&store), OwnerCredentials::new("dream-state-rit"), 0, 100)
            .expect("open estate");
        Self { coordinator, handle, store }
    }

    /// Capture one drawer through the coordinator at `NOW_MILLIS`; returns its id.
    pub fn capture_drawer(&self) -> String {
        self.coordinator.capture(&self.handle, CaptureFrame::new(
            "A drawer awaiting maintenance", CaptureChannel::Typed, "maintenance",
            LatticeAnchor::udc("000"), "integration", "no-embedding",
        ), NOW_MILLIS).expect("capture drawer").id
    }

    pub fn seed_used_pair(&self) -> Vec<String> {
        let ids: Vec<String> = (0..2).map(|index| {
            self.coordinator.capture(&self.handle, CaptureFrame::new(
                format!("dream-state drawer {index}"), CaptureChannel::Typed, "dream-state",
                LatticeAnchor::udc("000"), "integration", "no-embedding",
            ), NOW_MILLIS).expect("capture drawer").id
        }).collect();
        let traces: Vec<_> = ids.iter().enumerate().map(|(index, id)| RecallTraceItem::new(
            format!("dream-state-trace-{index}"), id, "2023-11-14T22:13:20.000Z",
            None, RecallTraceItem::FLAG_USED,
        )).collect();
        self.coordinator.insert_recall_traces_at(&self.handle, &traces, NOW_MILLIS).expect("seed used traces");
        let stored = self.coordinator.recent_recall_traces(
            &self.handle, "2023-11-14T22:13:20.000Z", "2023-11-14T22:13:20.000Z",
        ).expect("stored traces");
        assert_eq!(stored.len(), 2);
        assert!(stored.iter().all(|trace| trace.used() && ids.contains(&trace.target)));
        ids
    }

    pub fn close(&mut self) {
        self.coordinator.close(&self.handle).expect("close estate");
    }
}
