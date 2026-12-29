// begin_deferred_vector_index.rs: `Corpus::begin_deferred_vector_index`, enters deferred-index mode for a drain burst.

use super::*;

impl Corpus {
    /// Enter deferred-index mode on the vector store for a drain burst. The
    /// ingest drain (corpus_ingest_queue) calls this before ingesting a drained
    /// batch so the burst's resident-index rebuilds collapse into a single rebuild
    /// at `publish_vector_index()` — O(N) bulk import instead of O(N²). `vector_store`
    /// is module-private, so the ingest-queue module reaches it through this seam.
    pub(crate) fn begin_deferred_vector_index(&self) -> CorpusKitResult<()> {
        self.vector_store
            .begin_deferred_index()
            .map_err(|e| CorpusKitError::StoreUnavailable(format!("{:?}", e)))
    }
}
