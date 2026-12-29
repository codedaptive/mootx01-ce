//! Shared fixtures for the telemetry tests: the capturing sink and the storage.

use std::sync::Mutex;
use intellectus_lib::{StatSample, StatsSink};
use persistence_kit::{
    inmemory::InMemoryStorage, ColumnDeclaration, SchemaDeclaration, Storage, TableDeclaration,
};
use uuid::Uuid;

// ─── Capturing sink ───────────────────────────────────────────────────────────

/// Records every received StatSample. Thread-safe via Mutex.
pub(super) struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
}

impl CapturingSink {
    pub(super) fn new() -> Self {
        CapturingSink { samples: Mutex::new(Vec::new()) }
    }

    pub(super) fn all_samples(&self) -> Vec<StatSample> {
        self.samples.lock().unwrap().clone()
    }

    pub(super) fn count_prefix(&self, prefix: &str) -> usize {
        self.samples.lock().unwrap().iter().filter(|s| {
            matches!(s, StatSample::Metric { name, .. } if name.starts_with(prefix))
        }).count()
    }

    pub(super) fn find_named(&self, metric_name: &str) -> Option<StatSample> {
        self.samples.lock().unwrap().iter().find(|s| {
            matches!(s, StatSample::Metric { name, .. } if name == metric_name)
        }).cloned()
    }
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

// ─── Storage fixture ─────────────────────────────────────────────────────────

pub(super) fn make_storage() -> InMemoryStorage {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let schema = SchemaDeclaration::new(
        "pk-telem-test",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("payload"),
            ],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open storage");
    storage
}
