// corpus_content_store.rs: `CorpusContentStore`, the standalone-mode canonical-content authority.

use super::{CorpusContentRecord, CorpusContentSource};
use crate::error::CorpusKitError;

/// The full canonical-content authority — the standalone-mode surface.
/// Nothing conforms to this on the attached path (the configuration
/// rejects it structurally).
pub trait CorpusContentStore: CorpusContentSource {
    /// Insert or update canonical content. Computes the digest, bumps the
    /// revision iff the text changed, journals an upsert change.
    /// Re-putting identical text is a no-op (idempotence anchor).
    fn put(
        &self,
        text: &str,
        id: &str,
        now_millis: i64,
    ) -> Result<CorpusContentRecord, CorpusKitError>;

    /// Remove canonical content and journal a remove change carrying the
    /// removed revision. Removing an absent ID is a no-op.
    fn remove(&self, id: &str, now_millis: i64) -> Result<(), CorpusKitError>;
}
