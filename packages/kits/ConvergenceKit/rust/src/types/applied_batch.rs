use std::collections::HashMap;
use std::sync::Arc;
use uuid::Uuid;
use persistence_kit::Storage;

/// Summary of one inbound pull batch delivered to the post-apply integrity hook.
///
/// The hook receives this value after every pull in which at least one record
/// was applied. The `storage` handle is the same `Arc<dyn Storage>` the pull
/// used; writes made through it use `upsert`/`insert`/`delete` (not the
/// `_sync` variants), so they emit `ChangeOrigin::Local` and flow into the
/// observer workers' outbox — satisfying the hook-writes-must-ship invariant.
///
/// ## Atomicity caveat
///
/// PersistenceKit exposes no batch-transaction API. The hook runs after all
/// batch records have been applied but NOT in a containing transaction. Design
/// hooks to be idempotent.
pub struct AppliedBatch {
    /// PersistenceKit storage the pull applied against.
    pub storage: Arc<dyn Storage>,
    /// Row keys upserted (inserted or updated) during this batch, keyed by
    /// table name. Rows rejected by LWW do not appear here.
    pub applied_by_table: HashMap<String, Vec<Uuid>>,
    /// Row keys whose tombstones were applied (hard-deleted), keyed by table.
    pub deleted_by_table: HashMap<String, Vec<Uuid>>,
}
