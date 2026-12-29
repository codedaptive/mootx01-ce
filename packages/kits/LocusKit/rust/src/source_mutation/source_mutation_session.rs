use persistence_kit::error::StorageResult;
use persistence_kit::{RowStore, StorageRow};
use std::sync::Arc;

/// One source transaction's view of its drawer writes. `&self` because the
/// transaction's row store is shared; a session keeps its state behind
/// interior mutability.
pub trait SourceMutationSession: Send + Sync {
    /// One drawer row changed: `before` is the row before the write (None on
    /// insert), `after` the row after it (None on delete). Rows whose content,
    /// parent node, tombstone and low 12 adjective bits are all unchanged are
    /// not reported. `now` is epoch milliseconds.
    fn observe(&self, before: Option<&StorageRow>, after: Option<&StorageRow>, rows: &Arc<dyn RowStore>, now: i64) -> StorageResult<()>;
    /// The transaction body returned; called once, before commit. An error
    /// rolls the whole source transaction back.
    fn finish(&self, rows: &Arc<dyn RowStore>, now: i64) -> StorageResult<()>;
}
