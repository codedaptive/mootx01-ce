// `SerialLaneScheduler::new` and `SerialLaneScheduler::for_estate`: building a
// lane from injected parts or from an estate's backend configuration.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, SqliteStorage};
use queuekit::{DrainLease, PersistenceKitBackend, QueueKit};
use uuid::Uuid;

use super::{Dispatcher, SerialLaneScheduler, SignalsQueue, SIGNAL_STREAM_ID};
use crate::brain::scheduler::api::*;
use crate::brain::scheduler::schedule::{QueueOpenStep, SchedulerError};
use crate::coordinator::EstateCoordinator;
use crate::handle::EstateHandle;

impl<D: Dispatcher> SerialLaneScheduler<D> {
    /// Construct the scheduler with an explicitly supplied queue, drain lease,
    /// and HLC. Use `for_estate` to mint a lane from an estate's configuration.
    ///
    /// This injection path has no GC probe, so `sweep_stale_in_flight` is a no-op.
    pub fn new(
        handle: EstateHandleID,
        dispatcher: D,
        queue: SignalsQueue,
        drain_lease: Option<DrainLease>,
        hlc: substrate_types::hlc::HLCGenerator,
    ) -> Self {
        Self {
            handle,
            dispatcher,
            signals: HashMap::new(),
            queue,
            drain_lease,
            signals_probe: None,
            hlc,
            drain_order_log: Vec::new(),
        }
    }

    /// Mint the estate's signals lane, using a non-frozen SQLite estate's durable
    /// queue sibling and drain lease. Frozen handles, other backends and absent
    /// storage use a transient in-memory queue with no drain or GC probe lease;
    /// frozen handles never derive or open the queue sibling.
    ///
    /// NeuronKit's autonomic governor is the production caller; it mints its
    /// standing-signals lane here and retains ownership of the scheduler.
    ///
    /// # Errors
    ///
    /// On a non-frozen SQLite estate, returns `SchedulerError::QueueOpenFailed`
    /// if deriving the queue sibling, opening its storage, or initializing its
    /// schema fails, or if the sibling's backend is not SQLite. The error names
    /// the failed step and includes the stringified source error; no replacement
    /// lane is minted.
    pub fn for_estate(
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
        dispatcher: D,
    ) -> Result<Self, SchedulerError> {
        let estate_uuid = Uuid::from_bytes(handle.estate_uuid);
        let handle_id = estate_uuid.to_string();
        let uuid_bytes = handle.estate_uuid;
        let node_id = u32::from_be_bytes([
            uuid_bytes[0], uuid_bytes[1], uuid_bytes[2], uuid_bytes[3],
        ]) as i32;
        let hlc = substrate_types::hlc::HLCGenerator::new(node_id);
        let storage = coordinator.storages.get(handle);
        let transient_estate_id = storage
            .map(|storage| storage.configuration().estate_id)
            .unwrap_or(estate_uuid);

        if let Some(storage) = storage.filter(|storage| {
            matches!(storage.configuration().backend, BackendConfiguration::Sqlite { .. })
                && !coordinator.is_frozen_handle(handle)
        }) {
            let sibling_cfg = storage
                .configuration()
                .queue_sibling("queue.sqlite")
                .map_err(|e| SchedulerError::QueueOpenFailed {
                    step: QueueOpenStep::QueueSibling,
                    detail: e.to_string(),
                })?;
            let estate_dir = match &sibling_cfg.backend {
                BackendConfiguration::Sqlite { path, .. } => Path::new(path)
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .to_path_buf(),
                _ => {
                    return Err(SchedulerError::QueueOpenFailed {
                        step: QueueOpenStep::QueueSibling,
                        detail: "queue sibling backend is not SQLite".to_string(),
                    });
                }
            };
            let queue_storage = Arc::new(SqliteStorage::new(sibling_cfg).map_err(|e| {
                SchedulerError::QueueOpenFailed {
                    step: QueueOpenStep::SqliteStorageNew,
                    detail: e.to_string(),
                }
            })?);
            PersistenceKitBackend::open_schema(queue_storage.as_ref()).map_err(|e| {
                SchedulerError::QueueOpenFailed {
                    step: QueueOpenStep::OpenSchema,
                    detail: e.to_string(),
                }
            })?;
            let queue: SignalsQueue =
                QueueKit::new(Box::new(PersistenceKitBackend::new(queue_storage)));
            let owner = format!("pid-{}-{handle_id}", std::process::id());
            let lease = DrainLease::new(&estate_dir, SIGNAL_STREAM_ID, owner);
            let probe_owner = format!("gc-probe-{}", estate_uuid.simple());
            let mut scheduler = Self::new(handle_id, dispatcher, queue, Some(lease), hlc);
            scheduler.signals_probe = Some(DrainLease::new(
                &estate_dir,
                SIGNAL_STREAM_ID,
                probe_owner,
            ));
            return Ok(scheduler);
        }

        let storage = Arc::new(InMemoryStorage::with_estate(transient_estate_id));
        PersistenceKitBackend::open_schema(storage.as_ref())
            .expect("InMemoryStorage open_schema cannot fail");
        let queue: SignalsQueue = QueueKit::new(Box::new(PersistenceKitBackend::new(storage)));
        Ok(Self::new(handle_id, dispatcher, queue, None, hlc))
    }
}
