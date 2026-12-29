//! `CachingRowStore::temporal_query`: the keyed read path shared by present and as-of queries.

use super::extract_key::extract_key;
use super::{CachingRowStore, TemporalCacheKey};
use crate::error::StorageResult;
use crate::predicate::{OrderClause, StoragePredicate};
use crate::types::{RowHandle, StorageRow};
use substrate_types::AsOfCoordinate;

impl CachingRowStore {
    /// Shared implementation for both present and as-of queries with
    /// temporal cache key isolation.
    pub(super) fn temporal_query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        as_of: AsOfCoordinate,
    ) -> StorageResult<Vec<StorageRow>> {
        if self.config.enabled {
            if let Some(key) = extract_key(predicate) {
                let handle = RowHandle::new(table, key);
                let cache_key = TemporalCacheKey::new(handle, as_of);
                let (cached, miss_generation) = {
                    let mut state = self.state.lock().unwrap();
                    (state.get(&cache_key), state.generation)
                };
                if let Some(row) = cached {
                    return Ok(vec![row]);
                }
                // Cache miss: query backing store with temporal coordinate.
                let rows = match as_of {
                    AsOfCoordinate::Present => {
                        self.backing.query(table, predicate, order_by, limit, offset)?
                    }
                    AsOfCoordinate::AsOf(_) => {
                        self.backing.query_as_of(table, predicate, order_by, limit, offset, Some(as_of))?
                    }
                };
                if rows.len() == 1 {
                    let mut state = self.state.lock().unwrap();
                    // A write/transaction eviction during the backing read wins.
                    if state.generation == miss_generation {
                        state.admit(cache_key, rows[0].clone(), &self.config);
                    }
                }
                return Ok(rows);
            }
        }
        // All other predicates pass through; no query-result caching.
        match as_of {
            AsOfCoordinate::Present => {
                self.backing.query(table, predicate, order_by, limit, offset)
            }
            AsOfCoordinate::AsOf(_) => {
                self.backing.query_as_of(table, predicate, order_by, limit, offset, Some(as_of))
            }
        }
    }
}
