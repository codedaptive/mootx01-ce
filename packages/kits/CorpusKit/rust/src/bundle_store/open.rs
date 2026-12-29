// open.rs: `BundleStore::new`, `open` and the hash-on-write configuration they build.

use super::{BundleStore, ParentChainCache};
use crate::error::CorpusKitResult;
use persistence_kit::{HashOnWriteConfig, HashingRowStore, Storage, TypedValue};
use std::collections::HashSet;
use std::sync::Arc;
use substrate_lib::merkle_hash;

impl BundleStore {
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        let parent_cache = Arc::new(ParentChainCache::default());
        let hashing_store = Arc::new(HashingRowStore::new(
            storage.row_store(),
            Self::hash_config(Arc::clone(&parent_cache)),
            None,
        ));

        BundleStore {
            storage,
            hashing_row_store: hashing_store,
            parent_chain_cache: parent_cache,
        }
    }

    /// The hash-on-write configuration of the chunk decorator: `chunks` rows
    /// are hashed with `merkle_hash::leaf` over their text, and their parent
    /// chain comes from `cache`. Built for the storage's row store at
    /// construction and again for a transaction block's row store by
    /// `insert_into` (PERSISTENCEKIT_SPEC B-2a).
    pub(super) fn hash_config(cache: Arc<ParentChainCache>) -> HashOnWriteConfig {
        let mut hashable_tables = HashSet::new();
        hashable_tables.insert("chunks".to_string());
        HashOnWriteConfig {
            hashable_tables,
            hash_provider: Box::new(|_table, row_key, values| {
                // Extract chunk text for hashing. Vectors live in
                // SynapseKit (not inline), so vector input is empty.
                let content_bytes: Vec<u8> = match values.get("text") {
                    Some(TypedValue::Text(t)) => t.as_bytes().to_vec(),
                    _ => Vec::new(),
                };
                let id_bytes = *row_key.as_bytes();
                merkle_hash::leaf(&id_bytes, &content_bytes, &[])
            }),
            parent_chain_provider: Box::new(move |_table, row_key| cache.get(row_key)),
        }
    }

    /// Convenience: open the storage with the bundle-store schema
    /// and return the store.
    pub fn open(storage: Arc<dyn Storage>) -> CorpusKitResult<Self> {
        crate::open_current_schemas::open_current_schemas(
            storage.as_ref(),
            &[
                Self::schema_declaration(),
                crate::erasure_store::CorpusErasureStore::schema_declaration(),
                crate::sync_engine_state_store::CorpusSyncEngineStateStore::schema_declaration(),
            ],
            &[],
        )?;
        let store = BundleStore::new(storage);
        store.recompute_all_corpus_merkle_roots()?;
        Ok(store)
    }
}
