//! `EstateCoordinator::migration_registered_corpus`.

use super::*;

impl EstateCoordinator {
    #[doc(hidden)]
    pub fn migration_registered_corpus(
        &self,
        handle: &EstateHandle,
    ) -> Option<Arc<CorpusContentEngine>> {
        self.corpus_kits.get(handle).map(Arc::clone)
    }
}
