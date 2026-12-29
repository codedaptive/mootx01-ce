use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::node_store::NodeStore;
use std::sync::Arc;

impl Estate {
    /// Get a reference to the node store, returning an error if not set.
    pub(super) fn node_store_ref(&self) -> Result<Arc<NodeStore>, LocusKitError> {
        self.node_store
            .clone()
            .ok_or_else(|| LocusKitError::DatabaseUnavailable(
                "MerkleRollup: node store not available".to_string(),
            ))
    }
}
