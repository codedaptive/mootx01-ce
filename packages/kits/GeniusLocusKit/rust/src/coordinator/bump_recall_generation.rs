//! `EstateCoordinator::bump_recall_generation`: Bump the recall mutation generation of `handle` and
//! drop its fetch cache: every write verb, duty run and registration that can change what a recall
//! reads calls it, so a cached fetch from before the write never serves after it.

use super::*;

impl EstateCoordinator {
    /// Bump the recall mutation generation of `handle` and drop its fetch
    /// cache: every write verb, duty run and registration that can change
    /// what a recall reads calls it, so a cached fetch from before the write
    /// never serves after it.
    pub(crate) fn bump_recall_generation(&self, handle: &EstateHandle) {
        let mut generations = self.recall_generations.borrow_mut();
        let generation = generations.entry(*handle).or_insert(0);
        *generation = generation.wrapping_add(1);
        self.recall_fetch_caches.borrow_mut().remove(handle);
    }
}
