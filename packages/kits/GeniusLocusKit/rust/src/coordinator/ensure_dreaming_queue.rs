//! `EstateCoordinator::ensure_dreaming_queue`: Lazy-mount the per-estate dreaming queue and its HLC
//! generator for an open handle; a stale handle mounts nothing.
//! `EstateCoordinator::build_inmemory_dreaming_queue`: Build a transient in-memory dreaming queue
//! for frozen handles, open estates with non-SQLite or no storage, and the fallback when SQLite
//! open fails.

use super::*;

impl EstateCoordinator {
    // MARK: - dreaming queue

    /// Lazy-mount the per-estate dreaming queue and its HLC generator.
    ///
    /// Called for explicit mounts, duties, checkpoints, qualifying
    /// external-origin scored recalls on non-frozen handles (their dreaming
    /// item and trace job), and the recall-trace writer and readers' drain
    /// (`write_recall_trace_jobs`). Subsequent calls
    /// are no-ops when the entry is already present in the map. A stale handle
    /// (closed or never opened: `estate_for` fails) returns before anything is
    /// built, so no entry is cached for it; callers that read the map find none.
    ///
    /// Takes `&self` via `RefCell` interior mutability so callers from `recall_scored`
    /// (which is `&self` and has many callers) do not need to become `&mut self`.
    ///
    /// Backend selection mirrors `SerialLaneScheduler::for_estate`:
    ///   - Frozen handle → transient `InMemoryStorage`-backed backend for the
    ///     handle, without deriving or opening the queue sibling.
    ///   - Non-frozen SQLite estate → `queue_sibling("queue.sqlite")` →
    ///     `SqliteStorage` → `PersistenceKitBackend`, sharing the encrypted sibling
    ///     with the encode and signals streams.
    ///   - Open estate with InMemory / PostgreSQL / no storage → transient
    ///     `InMemoryStorage` backend.
    /// No `DrainLease` is acquired here; the lease is the drainer's concern.
    ///
    /// HLC nodeID derivation (same as `SerialLaneScheduler::for_estate`):
    /// first four estate UUID bytes big-endian → u32 → i32
    /// bit-cast. Each estate produces a distinguishable HLC family.
    ///
    /// On SQLite open failure: falls back to a transient in-memory backend and
    /// logs to stderr. The queue-open failure does not fail recall.
    pub(crate) fn ensure_dreaming_queue(&self, handle: &EstateHandle) {
        // A stale handle gets no queue; an entry already present needs no work.
        if self.estate_for(handle).is_err() || self.dreaming_queues.borrow().contains_key(handle) {
            return;
        }

        // Derive HLC nodeID from the estate UUID (same as
        // SerialLaneScheduler::for_estate). `estate_uuid` is `[u8; 16]` so indexing
        // directly gives the raw UUID bytes in memory order.
        let uuid_bytes = handle.estate_uuid;
        let node_id_u32 = u32::from_be_bytes([
            uuid_bytes[0], uuid_bytes[1], uuid_bytes[2], uuid_bytes[3],
        ]);
        let node_id = node_id_u32 as i32;
        let hlc = substrate_types::hlc::HLCGenerator::new(node_id);

        if self.is_frozen_handle(handle) {
            let (queue, _) = Self::build_inmemory_dreaming_queue(handle);
            self.dreaming_queues.borrow_mut().insert(*handle, (queue, hlc));
            return;
        }

        let storage = self.storages.get(handle);
        let backend_config = storage.as_ref().map(|s| s.configuration().backend.clone());

        let queue: queuekit::QueueKit<Box<dyn queuekit::QueueBackend>> =
            match backend_config {
                Some(BackendConfiguration::Sqlite { .. }) => {
                    // Persistent estate: open the shared queue.sqlite sibling
                    // (same file encode and signals use). Encrypted at rest.
                    let sibling_result = storage
                        .as_ref()
                        .expect("storage is Some when backend is Sqlite")
                        .configuration()
                        .queue_sibling("queue.sqlite");
                    let sibling_cfg = match sibling_result {
                        Ok(cfg) => cfg,
                        Err(e) => {
                            eprintln!(
                                "DreamingQueue: queue_sibling failed for estate {:?}: {:?}. \
                                 Degrading dreaming lane to transient backend.",
                                handle.estate_uuid, e
                            );
                            let (q, _) = Self::build_inmemory_dreaming_queue(handle);
                            self.dreaming_queues.borrow_mut().insert(*handle, (q, hlc));
                            return;
                        }
                    };
                    let qs = match SqliteStorage::new(sibling_cfg) {
                        Ok(qs) => Arc::new(qs),
                        Err(e) => {
                            eprintln!(
                                "DreamingQueue: SqliteStorage::new failed (estate {:?}): {:?}. \
                                 Degrading to transient backend.",
                                handle.estate_uuid, e
                            );
                            let (q, _) = Self::build_inmemory_dreaming_queue(handle);
                            self.dreaming_queues.borrow_mut().insert(*handle, (q, hlc));
                            return;
                        }
                    };
                    if let Err(e) = PersistenceKitBackend::open_schema(qs.as_ref()) {
                        eprintln!(
                            "DreamingQueue: open_schema failed (estate {:?}): {:?}. \
                             Degrading to transient backend.",
                            handle.estate_uuid, e
                        );
                        let (q, _) = Self::build_inmemory_dreaming_queue(handle);
                        self.dreaming_queues.borrow_mut().insert(*handle, (q, hlc));
                        return;
                    }
                    let backend = PersistenceKitBackend::new(qs);
                    queuekit::QueueKit::new(Box::new(backend) as Box<dyn queuekit::QueueBackend>)
                }
                _ => {
                    // Open InMemory estate, Postgres estate (deferred per recall-driven dreaming),
                    // or open estate with no storage: all get a transient in-memory backend. No
                    // crash recovery needed for ephemeral estates.
                    let (q, _) = Self::build_inmemory_dreaming_queue(handle);
                    self.dreaming_queues.borrow_mut().insert(*handle, (q, hlc));
                    return;
                }
            };
        self.dreaming_queues.borrow_mut().insert(*handle, (queue, hlc));
        // A duty job claimed by a process that has since died stays in flight,
        // and a pending count never sees it: reset each stream's orphans now,
        // once per mount of the durable queue.
        self.reclaim_unheld_duty_streams(handle);
    }

    /// Build a transient in-memory dreaming queue for frozen handles, open
    /// estates with non-SQLite or no storage, and the fallback when SQLite open fails.
    pub(super) fn build_inmemory_dreaming_queue(
        handle: &EstateHandle,
    ) -> (queuekit::QueueKit<Box<dyn queuekit::QueueBackend>>, ()) {
        // Use the estate UUID as the InMemory store ID for diagnostic correlation.
        // `estate_uuid` is `[u8; 16]` — convert to `uuid::Uuid` for `with_estate`.
        let estate_uuid = Uuid::from_bytes(handle.estate_uuid);
        let storage = Arc::new(InMemoryStorage::with_estate(estate_uuid));
        PersistenceKitBackend::open_schema(storage.as_ref())
            .expect("InMemoryStorage open_schema cannot fail");
        let backend = PersistenceKitBackend::new(storage);
        let queue: queuekit::QueueKit<Box<dyn queuekit::QueueBackend>> =
            queuekit::QueueKit::new(Box::new(backend) as Box<dyn queuekit::QueueBackend>);
        (queue, ())
    }
}
