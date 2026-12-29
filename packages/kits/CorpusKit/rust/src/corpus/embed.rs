// embed.rs: `Corpus::embed`, embeds text with the default provider.

use super::*;

impl Corpus {
    /// Embed `text` using the corpus's DEFAULT signal.
    ///
    /// Exposes the embedding surface so GeniusLocusKit's RecallDirector
    /// can produce a probe `Engram` for the vector lane without accessing
    /// the provider directly.
    ///
    /// Returns an error when the embedding provider fails (e.g. empty input
    /// routed to a model that requires non-empty text).
    pub fn embed(&self, text: &str) -> CorpusKitResult<engram_lib::Engram> {
        let guard = self
            .default_slot()
            .handle
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("provider lock poisoned".into()))?;
        guard
            .provider()
            .embed(text)
            .map_err(|e| CorpusKitError::EmbeddingFailed(format!("{:?}", e)))
    }
}
