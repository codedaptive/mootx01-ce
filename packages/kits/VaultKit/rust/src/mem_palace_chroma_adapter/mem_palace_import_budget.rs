use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

use super::mem_palace_import_limits::MemPalaceImportLimits;

/// The running totals for one import, charged as rows and bytes arrive.
///
/// ONE budget is threaded through every read of a single palace — both
/// chroma collections, `tunnels.json`, and both knowledge-graph tables —
/// so `max_import_rows` and `max_materialized_bytes` are real totals for
/// the import rather than a per-query allowance that would silently
/// multiply by the number of stores.
#[derive(Debug)]
pub struct MemPalaceImportBudget {
    /// The ceilings this budget enforces.
    pub(super) limits: MemPalaceImportLimits,
    /// Rows charged so far, across every store.
    pub(super) rows_read: usize,
    /// Column-text bytes charged so far, across every store.
    pub(super) bytes_materialized: usize,
    /// Progress-handler callbacks observed so far. Shared with the
    /// handler closures installed on each connection, which rusqlite
    /// requires to be `Send + 'static` — hence the `Arc`.
    pub(super) progress_ticks: Arc<AtomicUsize>,
}

impl Default for MemPalaceImportBudget {
    fn default() -> Self {
        Self::new(MemPalaceImportLimits::default())
    }
}
