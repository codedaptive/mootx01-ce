use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use locus_kit::container_fingerprint_store::RoomLevelEntry;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::kg_fact::KGFact;
use locus_kit::manifest::ManifestValues;
use locus_kit::recall_trace_item::RecallTraceItem;
use locus_kit::tunnel::Tunnel;
use persistence_kit::storage::Storage;

/// Governor's manifest boundary observer; all exercised operations reach the real store.
pub(super) struct DreamStateManifestStore {
    pub inner: Arc<dyn DrawerStore>,
    pub writes: AtomicUsize,
}

impl DreamStateManifestStore {
    pub fn new(inner: Arc<dyn DrawerStore>) -> Self {
        Self { inner, writes: AtomicUsize::new(0) }
    }
}

impl DrawerStore for DreamStateManifestStore {
    fn storage(&self) -> Option<Arc<dyn Storage>> { self.inner.storage() }
    fn read_manifest(&self) -> Result<ManifestValues, LocusKitError> {
        self.inner.read_manifest()
    }
    fn get_meta(&self, key: &str) -> Result<Option<String>, LocusKitError> {
        self.inner.get_meta(key)
    }
    fn set_meta(&self, key: &str, value: &str) -> Result<(), LocusKitError> {
        if key == "neuronkit.dreaming.state" {
            self.writes.fetch_add(1, Ordering::SeqCst);
        }
        self.inner.set_meta(key, value)
    }
    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> { self.inner.all_drawers() }
    fn all_tunnels(&self) -> Result<Vec<Tunnel>, LocusKitError> { self.inner.all_tunnels() }
    fn all_kg_facts(&self) -> Result<Vec<KGFact>, LocusKitError> { self.inner.all_kg_facts() }
    fn recent_recall_traces(&self, since: &str, now: &str) -> Result<Vec<RecallTraceItem>, LocusKitError> {
        self.inner.recent_recall_traces(since, now)
    }
    fn room_level_fingerprints(&self) -> Result<Vec<RoomLevelEntry>, LocusKitError> {
        self.inner.room_level_fingerprints()
    }
    fn rebuild_container_fingerprints(&self, now: i64) -> Result<(), LocusKitError> {
        self.inner.rebuild_container_fingerprints(now)
    }
}
