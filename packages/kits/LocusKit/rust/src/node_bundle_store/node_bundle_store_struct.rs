use persistence_kit::storage::Storage;
use std::sync::Arc;

/// The per-node count-vector store.
pub struct NodeBundleStore {
    pub(super) storage: Arc<dyn Storage>,
}
