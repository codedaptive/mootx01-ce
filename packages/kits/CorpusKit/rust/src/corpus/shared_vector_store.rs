// shared_vector_store.rs: `Corpus::shared_vector_store`, the shared vector store handle.

use super::*;

impl Corpus {
    /// The estate's single dense vector store (binary Engram + float32 lanes),
    /// owned by this Corpus. The composition layer (GeniusLocusKit) borrows THIS
    /// instance for its scored-recall vector lane instead of constructing a second
    /// `VectorStore` over the same `vectors` table — one store, one resident array,
    /// one on-disk sidecar. CorpusKit owns the dense vector lane; the orchestrator
    /// reaches it through this accessor rather than reaching around the kit.
    pub fn shared_vector_store(&self) -> Arc<VectorStore> {
        Arc::clone(&self.vector_store)
    }
}
