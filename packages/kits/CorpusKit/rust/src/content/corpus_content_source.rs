// corpus_content_source.rs: `CorpusContentSource`, the read surface the indexing engine consumes.

use super::{CorpusContentChangeBatch, CorpusContentId, CorpusContentRecord};
use crate::error::CorpusKitError;
use std::collections::HashMap;

/// The read surface the indexing engine consumes — declared by CorpusKit,
/// implemented by the standalone `CorpusDocumentStore` and by GLK's
/// LocusKit-backed adapter (composition: GLK owns the adapter; LocusKit
/// never depends on corpus-kit).
pub trait CorpusContentSource: Send + Sync {
    /// Resolve the CURRENT record for `id`, or None when the ID does not
    /// resolve to live content.
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError>;

    /// Batch-resolve CURRENT records for a set of IDs. The returned map
    /// contains only IDs that resolve to live content; absent IDs are
    /// omitted. Default implementation falls back to N serial `record`
    /// calls; implementors backed by a SQL store should override with a
    /// single WHERE…IN query.
    fn records_for(
        &self,
        ids: &[&str],
    ) -> Result<HashMap<String, CorpusContentRecord>, CorpusKitError> {
        let mut result = HashMap::new();
        for id in ids {
            if let Some(record) = self.record(id)? {
                result.insert(id.to_string(), record);
            }
        }
        Ok(result)
    }

    /// Enumerate content changes after `cursor` (None = from the start),
    /// at most `limit` entries, in stable feed order.
    fn changes(
        &self,
        cursor: Option<&str>,
        limit: usize,
    ) -> Result<CorpusContentChangeBatch, CorpusKitError>;

    /// Every live content ID, in an order the implementor defines and keeps
    /// deterministic: the same live set gives the same sequence on every
    /// call. Rebuilds stream in this order; a caller that needs ID order
    /// sorts the result itself.
    ///
    /// Shipping implementors:
    /// - `CorpusDocumentStore`: ascending ID order (byte comparison).
    /// - GeniusLocusKit's `LocusDrawerContentSource` (`intake.rs`):
    ///   training order, `filed_at` ascending, then content by UTF-8 bytes,
    ///   then id with ASCII case folded, then id by stored bytes.
    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError>;

    /// At most `limit` live IDs in deterministic order. Storage-backed
    /// production sources must override and push the limit into their query.
    fn active_content_ids_limited(&self, limit: usize) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        let mut ids = self.active_content_ids()?;
        ids.truncate(limit);
        Ok(ids)
    }
}
