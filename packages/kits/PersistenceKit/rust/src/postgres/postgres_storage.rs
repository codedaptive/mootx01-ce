//! `PostgresStorage`, the PostgreSQL backend, and `SharedSchema`, its registered declarations.

use super::*;

// ─────────────────────────────────────────────────────────────────────
// Storage assembly.
// ─────────────────────────────────────────────────────────────────────

/// The merged schema declarations registered on this storage, shared read-only
/// across all per-operation pool checkouts. Reads take each column's type from
/// it and select only its declared columns.
///
/// Registration happens as each hop commits (`apply_schema_locked`), so a layout
/// can be registered by an open that later fails. On a nil-start open the first
/// registration takes the target's declared kit id, version (the target's, not
/// the hop's), indices and migrations, with the table layouts the committed hops
/// left; the first hop seeds each declared table with the columns present on
/// disk. A later hop that fails leaves those committed layouts registered and
/// keeps the failed hop's changes out of them. On a non-nil start each committed
/// hop merges its tables into the existing registration, which keeps its own
/// metadata. The full target declaration is merged only after every hop and
/// every declared index has succeeded.
pub(super) struct SharedSchema {
    pub(super) schema: Option<SchemaDeclaration>,
}

pub struct PostgresStorage {
    pub(super) config: EstateConfiguration,
    pub(super) pool: Arc<Pool>,
    pub(super) schema: Arc<Mutex<SharedSchema>>,
    pub(super) observers: Arc<ObserverRegistry>,
    /// Dataset schema cache — keyed by `dataset_table_name(id)`.
    ///
    /// Populated by `PgDatasetStore::create_dataset`; consumed by `append_rows`
    /// (PK pre-sort), `query_rows` (projection + row decoding), and
    /// `column_stats` (column type for aggregate decoding).
    pub(super) dataset_schemas: Arc<Mutex<HashMap<String, crate::dataset_store::DatasetSchema>>>,
    pub(super) cache: Option<Arc<CachingRowStore>>,
    pub(super) invalidator: Option<crate::cache_invalidator::CacheInvalidatorRunner>,
    pub(super) skip_summary_sink: SharedSkipSummarySink,
}
