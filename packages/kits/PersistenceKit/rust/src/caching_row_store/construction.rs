//! `CachingRowStore` construction and invalidation.

use super::{CacheState, CachingRowStore, ParentChainProvider};
use crate::cache_config::EstateCacheConfig;
use crate::row_store::RowStore;
use crate::types::{RowHandle, RowKey};
use std::sync::{Arc, Mutex};

impl CachingRowStore {
    /// Wrap `backing` with an in-memory LRU hot tier governed by `config`.
    ///
    /// `parent_chain_provider`: optional callback that returns the
    /// Merkle-aggregate parent chain for a changed row. When set,
    /// writes evict cached aggregates for every node in the chain.
    pub fn new(
        backing: Arc<dyn RowStore>,
        config: EstateCacheConfig,
    ) -> Self {
        CachingRowStore {
            backing,
            config,
            parent_chain_provider: None,
            state: Mutex::new(CacheState::new()),
        }
    }

    /// Wrap `backing` with an in-memory LRU hot tier and a parent-chain
    /// callback for Merkle-aggregate invalidation.
    pub fn with_parent_chain(
        backing: Arc<dyn RowStore>,
        config: EstateCacheConfig,
        provider: ParentChainProvider,
    ) -> Self {
        CachingRowStore {
            backing,
            config,
            parent_chain_provider: Some(provider),
            state: Mutex::new(CacheState::new()),
        }
    }

    /// Invalidate cached present-read entries. Called by `CacheInvalidator`
    /// when an external write arrives via `StorageObserver`. Pass `key: None`
    /// to evict all present entries for `table`.
    ///
    /// Snapshot-read entries (AsOf(hlc)) are never evicted because the
    /// pinned snapshot data is immutable.
    pub fn invalidate(&self, table: &str, key: Option<RowKey>) {
        if !self.config.enabled {
            return;
        }
        let mut state = self.state.lock().unwrap();
        match key {
            Some(k) => {
                state.evict_present(&RowHandle::new(table, k));
                drop(state);
                self.invalidate_parent_chain(table, k);
            }
            None => state.evict_all_present_for_table(table),
        }
    }

    /// Evict cached Merkle-aggregate entries for every node in the parent
    /// chain. No-op when no provider is registered.
    pub(super) fn invalidate_parent_chain(&self, table: &str, key: RowKey) {
        if let Some(ref provider) = self.parent_chain_provider {
            let chain = provider(table, key);
            let mut state = self.state.lock().unwrap();
            for parent_handle in &chain {
                state.evict_present(parent_handle);
            }
        }
    }
}
