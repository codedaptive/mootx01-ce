// open.rs: `Corpus::open`, the N=1 constructor.

use super::*;

impl Corpus {
    /// Construct a Corpus against a PersistenceKit Storage.
    ///
    /// - `storage`: A `Arc<dyn Storage>` instance.
    /// - `model`: Embedding model configuration. Defaults to
    ///   `EmbeddingModelConfig::Deterministic`.
    ///
    /// This is the N=1 entry point: it delegates to `open_many` with a one-element
    /// vec, so there is one code path. The signature is kept so existing
    /// `Corpus::open` call sites compile unchanged.
    pub fn open(storage: Arc<dyn Storage>, model: EmbeddingModelConfig) -> CorpusKitResult<Self> {
        Self::open_many(storage, vec![model])
    }
}
