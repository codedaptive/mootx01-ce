// PersistenceKitBackend: the PersistenceKit-backed QueueBackend and its opening contract.

use std::sync::Arc;

use persistence_kit::storage::Storage;

use crate::backend::QueueClaimGate;

/// PersistenceKit-backed QueueBackend.
///
/// Stores jobs durably in a PersistenceKit `Storage` instance.
/// Upholds QUEUEKIT_SPEC I-3 (claim atomicity) and I-4 (HLC ordering).
///
/// # Opening contract (QUEUEKIT_SPEC B-9)
///
/// Before the first read or write on a `Storage` instance, the QueueKit schema
/// declaration must be registered on THAT instance, in one of two ways:
/// - **create:** [`PersistenceKitBackend::open_schema`]`(&*storage)`, which calls
///   `storage.open(&QueueKitSchema::declaration())` and creates the table and
///   indices when absent;
/// - **attach:** `storage.open_existing(&QueueKitSchema::declaration())`, when
///   another opener already created the table on that estate; it validates and
///   registers the declaration without DDL or any persistent write.
///
/// Declarations are per instance: opening the schema on one `Storage` does not
/// declare it on another instance over the same estate. A row operation (a
/// read or write of the jobs table) on an instance without the declaration is
/// refused by the storage, and the refusal surfaces as `QueueError::WriteFailed`
/// from `write` and `write_batch`, and as `QueueError::BackendUnavailable` from
/// every other operation; never as an empty result, a zero count or `None`. A
/// call that reaches no row is not refused: for example, `drain_available` or
/// `drain_available_for_stream` with `limit == 0`, `write_batch` or
/// `complete_batch` of nothing, and
/// `release_jobs` of no ids return their empty result without touching the
/// table. In `watch`, a failed observer subscription is
/// `QueueError::WatcherFailed`, and an error the handler returns ends the
/// watch unchanged.
///
/// ```
/// use std::sync::Arc;
/// use persistence_kit::inmemory::InMemoryStorage;
/// use persistence_kit::storage::Storage;
/// use persistence_kit::{BackendConfiguration, EstateConfiguration};
/// use queuekit::{PersistenceKitBackend, QueueBackend, QueueKitSchema};
///
/// // Create: declare the schema on the instance, then mount the backend on it.
/// let storage = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
///     uuid::Uuid::new_v4(),
///     BackendConfiguration::InMemory,
/// )));
/// PersistenceKitBackend::open_schema(&*storage)?;
/// let backend = PersistenceKitBackend::new(storage);
/// assert_eq!(backend.pending_count()?, 0);
///
/// // Attach: a storage instance over an estate another opener already
/// // created registers the declaration on itself before the backend is mounted.
/// fn attach(storage: Arc<dyn Storage>) -> Result<PersistenceKitBackend, Box<dyn std::error::Error>> {
///     storage.open_existing(&QueueKitSchema::declaration())?;
///     Ok(PersistenceKitBackend::new(storage))
/// }
/// # let _ = attach;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// `Clone` shares the SAME underlying `Arc<dyn Storage>` — both handles read
/// and write the one queue table. This lets a background drain worker hold its
/// own backend handle (for `watch`/`drain_available`/`complete`) over the same
/// storage the enqueue side writes to, without moving the original out of the
/// coordinator.
#[derive(Clone)]
pub struct PersistenceKitBackend {
    pub(crate) storage: Arc<dyn Storage>,
    pub(crate) claim_gate: Option<Arc<dyn QueueClaimGate>>,
}
