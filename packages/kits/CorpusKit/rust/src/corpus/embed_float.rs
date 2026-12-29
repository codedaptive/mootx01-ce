// embed_float.rs: `Corpus::embed_float`, the default provider's float embedding.

use super::*;

impl Corpus {
    /// Embed the query text into the pooled dense float vector — the
    /// probe for the dense float recall lane. Delegates to the DEFAULT signal's
    /// `embed_float`. Providers without a float lane error; the caller treats
    /// that as "this corpus has no float lane" and skips the dense lane rather
    /// than failing the whole recall. Empty input returns `[]`.
    pub fn embed_float(&self, text: &str) -> CorpusKitResult<Vec<f32>> {
        let guard = self
            .default_slot()
            .handle
            .lock()
            .map_err(|_| CorpusKitError::StoreUnavailable("provider lock poisoned".into()))?;
        guard
            .provider()
            .embed_float(text)
            .map_err(|e| CorpusKitError::EmbeddingFailed(format!("{:?}", e)))
    }
}
