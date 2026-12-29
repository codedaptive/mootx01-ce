//! `TransactionCacheEviction`: the guard that drops present-read entries when a transaction scope ends.

use super::CachingRowStore;
use substrate_types::AsOfCoordinate;

pub(crate) struct TransactionCacheEviction<'a>(pub(crate) Option<&'a CachingRowStore>);

impl Drop for TransactionCacheEviction<'_> {
    fn drop(&mut self) {
        if let Some(cache) = self.0 {
            let mut state = cache.state.lock().unwrap_or_else(|p| p.into_inner());
            state.generation = state.generation.wrapping_add(1);
            state.entries.retain(|key, _| key.as_of != AsOfCoordinate::Present);
            state.total_bytes = state.entries.values().map(|entry| entry.byte_size).sum();
        }
    }
}
