//! `CacheState`: the hot tier's entry map, LRU order, byte budget and invalidation generation.

use super::admission::{estimated_bytes, is_admissible};
use super::{CacheEntry, CacheState, TemporalCacheKey};
use crate::cache_config::EstateCacheConfig;
use crate::types::{RowHandle, StorageRow};
use std::collections::HashMap;
use substrate_types::AsOfCoordinate;

impl CacheState {
    pub(super) fn new() -> Self {
        CacheState {
            entries: HashMap::new(),
            access_counter: 0,
            total_bytes: 0,
            generation: 0,
        }
    }

    /// Return the cached row for `key`, updating its LRU position.
    pub(super) fn get(&mut self, key: &TemporalCacheKey) -> Option<StorageRow> {
        let entry = self.entries.get_mut(key)?;
        self.access_counter += 1;
        entry.access_order = self.access_counter;
        Some(entry.row.clone())
    }

    /// Admit `row` under `key` subject to the sensitivity gate and byte
    /// budget. Evicts LRU entries as needed.
    pub(super) fn admit(&mut self, key: TemporalCacheKey, row: StorageRow, config: &EstateCacheConfig) {
        if !config.enabled {
            return;
        }
        if !is_admissible(&row, config) {
            return;
        }
        let size = estimated_bytes(&row);
        if let Some(existing) = self.entries.remove(&key) {
            self.total_bytes -= existing.byte_size;
        }
        if config.ceiling_bytes > 0 {
            let ceiling = config.ceiling_bytes as usize;
            while !self.entries.is_empty() && self.total_bytes + size > ceiling {
                self.evict_lru();
            }
            if self.total_bytes + size > ceiling {
                return;
            }
        }
        self.access_counter += 1;
        self.total_bytes += size;
        self.entries.insert(
            key,
            CacheEntry {
                row,
                access_order: self.access_counter,
                byte_size: size,
            },
        );
    }

    /// Remove the present-read entry for `handle`. Snapshot entries
    /// (AsOf(hlc)) are left intact because pinned snapshot data is
    /// immutable — writes cannot invalidate them.
    pub(super) fn evict_present(&mut self, handle: &RowHandle) {
        self.generation = self.generation.wrapping_add(1);
        let key = TemporalCacheKey::new(handle.clone(), AsOfCoordinate::Present);
        if let Some(entry) = self.entries.remove(&key) {
            self.total_bytes -= entry.byte_size;
        }
    }

    /// Remove all present-read entries whose table matches. Snapshot
    /// entries are left intact.
    pub(super) fn evict_all_present_for_table(&mut self, table: &str) {
        self.generation = self.generation.wrapping_add(1);
        let to_remove: Vec<TemporalCacheKey> = self
            .entries
            .keys()
            .filter(|k| k.handle.table == table && k.as_of == AsOfCoordinate::Present)
            .cloned()
            .collect();
        for key in to_remove {
            if let Some(entry) = self.entries.remove(&key) {
                self.total_bytes -= entry.byte_size;
            }
        }
    }

    /// Evict the least-recently-used entry (smallest `access_order`). O(n)
    /// over entry count; acceptable for caches bounded by `ceiling_bytes`.
    /// Generation counts invalidations only: capacity eviction leaves a raced
    /// backing read current, so admitting that read is still safe.
    fn evict_lru(&mut self) {
        let lru = self
            .entries
            .iter()
            .min_by_key(|(_, e)| e.access_order)
            .map(|(k, _)| k.clone());
        if let Some(key) = lru {
            if let Some(entry) = self.entries.remove(&key) {
                self.total_bytes -= entry.byte_size;
            }
        }
    }
}
