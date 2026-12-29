// ranking_sources.rs: `Corpus::ranking_sources`, the chunk-to-source map recall ranks against.

use super::*;

impl Corpus {
    pub(super) fn ranking_sources(&self) -> CorpusKitResult<std::collections::HashMap<uuid::Uuid, String>> {
        let mut allowed = self.bundle_store.recall_sources()?;
        let csm = self.chunk_source_map.lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("chunk-source map lock poisoned".into()))?;
        allowed.retain(|id, _| csm.contains_key(id));
        Ok(allowed)
    }
}
