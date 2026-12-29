// Shared setup for the encoder-activation tests: the fixture clock, the estate
// openers and the two model-directory resolvers.

use std::path::PathBuf;
use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, ModelDirectoryResolving};
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
};

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn open_one() -> (EstateCoordinator, genius_locus_kit::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("encoder-act-test"), 0, i64::MAX)
        .expect("open must succeed");
    (coord, handle)
}

/// Resolver that points every model id at one fixed directory.
pub(super) struct FixedDirectoryResolver(pub(super) PathBuf);

impl ModelDirectoryResolving for FixedDirectoryResolver {
    fn model_dir_for(&self, _model_id: &str) -> Option<PathBuf> {
        Some(self.0.clone())
    }
}

/// Records every model ID the resolver is queried for; returns None so no
/// encoder loads. Shared via Arc so the test can inspect captured calls after
/// the coordinator owns the Box<dyn ModelDirectoryResolving>.
pub(super) struct SpyResolver(pub(super) std::sync::Arc<std::sync::Mutex<Vec<String>>>);

impl ModelDirectoryResolving for SpyResolver {
    fn model_dir_for(&self, model_id: &str) -> Option<PathBuf> {
        self.0.lock().unwrap().push(model_id.to_string());
        None
    }
}

/// Returns the coordinator, handle, AND the DrawerStore Arc so tests can
/// reach the estate's underlying storage for encoder_model_store reads.
pub(super) fn open_one_with_store() -> (EstateCoordinator, genius_locus_kit::EstateHandle, Arc<dyn DrawerStore>) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let store_ref = Arc::clone(&store);
    let handle = coord
        .open(store, OwnerCredentials::new("encoder-seed-test"), 0, i64::MAX)
        .expect("open must succeed");
    (coord, handle, store_ref)
}
