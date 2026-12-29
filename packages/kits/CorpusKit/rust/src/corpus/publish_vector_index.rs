// publish_vector_index.rs: `Corpus::publish_vector_index`, publishes the deferred vector index.

use super::*;

impl Corpus {
    /// Publish the deferred resident vector index (one rebuild) at the end of a
    /// drain burst / drain barrier. No-op when nothing was deferred.
    pub(crate) fn publish_vector_index(&self) -> CorpusKitResult<()> {
        self.vector_store
            .publish_resident_index()
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{:?}", e)))
    }
}
