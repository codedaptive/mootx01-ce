use std::sync::{Arc, Mutex};

use intellectus_lib::{StatSample, StatsSink};

use genius_locus_kit::EstateCoordinator;
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
    frames::CaptureFrame,
};

mod estate_tags;
mod fake_substrate;
mod scratch_db;

pub(super) use estate_tags::estate_tags_of;
pub(super) use fake_substrate::{origin, plan, FakeSubstrate, MIGRATION_NOW_MS};
pub(super) use scratch_db::ScratchDb;

// MARK: - Helpers: capturing sink

/// Records every received StatSample. Thread-safe via Mutex.
pub(super) struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
}

impl CapturingSink {
    pub(super) fn new() -> Self {
        CapturingSink {
            samples: Mutex::new(Vec::new()),
        }
    }

    /// Count samples with the given metric name.
    pub(super) fn count_named(&self, name: &str) -> usize {
        self.samples
            .lock()
            .unwrap()
            .iter()
            .filter(|s| {
                if let StatSample::Metric { name: n, .. } = s {
                    n == name
                } else {
                    false
                }
            })
            .count()
    }

    /// Return all samples with the given metric name.
    pub(super) fn all_named(&self, name: &str) -> Vec<StatSample> {
        self.samples
            .lock()
            .unwrap()
            .iter()
            .filter(|s| {
                if let StatSample::Metric { name: n, .. } = s {
                    n == name
                } else {
                    false
                }
            })
            .cloned()
            .collect()
    }
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

// MARK: - Helpers: estate builder

pub(super) const NOW: i64 = 1_700_000_000;
pub(super) const METRIC_RECIPE_RUN: &str = "cognitionkit.recipe.run";

/// Build an in-memory EstateCoordinator with the given contents captured.
/// Called BEFORE Intellectus::set_enabled(true) so estate setup does not
/// emit stray metrics into a capturing sink during tests that want to
/// count only recipe-run emissions.
pub(super) fn coord_with_rows(contents: &[&str]) -> (EstateCoordinator, genius_locus_kit::handle::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    for c in contents {
        let frame = CaptureFrame::new(
            *c,
            CaptureChannel::Typed,
            "study",
            LatticeAnchor::udc("0"),
            "alice",
            "test-v1",
        );
        coord.capture(&h, frame, NOW).unwrap();
    }
    (coord, h)
}

pub(super) fn unconfirmed() -> RecallFrame {
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}
