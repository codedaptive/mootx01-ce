// QueueCheckpointStore: retained checkpoint records in a PersistenceKit storage's QueueKit jobs table.

use persistence_kit::storage::Storage;
use std::sync::Arc;

/// Checkpoint records kept in the QueueKit jobs table of a PersistenceKit
/// storage, shared with the queue's `PersistenceKitBackend`.
///
/// Opening contract (QUEUEKIT_SPEC B-9): the store reads and writes the same
/// `Storage` instance as the backend it was built from, so that instance must
/// carry the QueueKit declaration before the store's first read or write,
/// through `PersistenceKitBackend::open_schema` (create) or
/// `storage.open_existing(&QueueKitSchema::declaration())` (attach). Declarations
/// are per instance. On an instance without the declaration every row operation
/// of this store is refused and surfaces as `QueueError::BackendUnavailable`,
/// never as `None`, an empty list or `false`. Calls that reach no row are not
/// refused: `is_persistent` reads only the storage configuration,
/// `acquire_drain_lease` holds a lease file beside a SQLite store (none on
/// InMemory) and never the table, `with_deferred_checkpoints` brackets `block`
/// with a WAL setting (a storage failure of that bracket is
/// `BackendUnavailable`; `block`'s value is returned as produced), and `commit`
/// of no writes or `payloads_by_id` of no ids returns without touching the
/// table.
#[derive(Clone)]
pub struct QueueCheckpointStore {
    pub(super) storage: Arc<dyn Storage>,
}
