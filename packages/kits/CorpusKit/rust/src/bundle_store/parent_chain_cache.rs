// parent_chain_cache.rs: the `ParentChainCache` the hash-on-write parent chain callback reads.

use std::collections::HashMap;
use std::sync::Mutex;
use uuid::Uuid;

/// Thread-safe cache mapping chunk UUIDs to their Merkle containment
/// parent chain. Populated by `BundleStore::insert` before each
/// `HashingRowStore` write so the synchronous `HashParentChainProvider`
/// callback can look up the corpus-level parent.
#[derive(Default)]
pub(super) struct ParentChainCache {
    cache: Mutex<HashMap<Uuid, (Uuid, Uuid)>>,
}

impl ParentChainCache {
    pub(super) fn set(&self, key: Uuid, parent: Uuid, grandparent: Uuid) {
        self.cache.lock().unwrap().insert(key, (parent, grandparent));
    }

    pub(super) fn get(&self, key: Uuid) -> Option<(Uuid, Uuid)> {
        self.cache.lock().unwrap().get(&key).copied()
    }

    pub(super) fn clear(&self) {
        self.cache.lock().unwrap().clear();
    }
}
