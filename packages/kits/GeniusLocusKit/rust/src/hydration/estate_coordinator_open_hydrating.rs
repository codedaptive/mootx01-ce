// hydration/estate_coordinator_open_hydrating.rs — `EstateCoordinator::open_hydrating`: hydrates an estate
// and admits it into the registry.

use std::sync::Arc;

use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::{inmemory::InMemoryStorage, storage::Storage};
use crate::audit::UnifiedAuditLog;
use crate::coordinator::EstateCoordinator;
use crate::handle::EstateHandle;
use crate::matrix::MatrixTier;
use super::{open_hydrating, HydrateError};
impl EstateCoordinator {
    /// Open a hydrated estate and admit it into the registry.
    ///
    /// Performs the full hydrate sequence (see module-level comment),
    /// then registers the opened estate under a fresh `EstateHandle` and
    /// stores the rebuilt `MatrixTier` in the coordinator's matrix map.
    ///
    /// # Arguments
    ///
    /// - `in_memory`:         Fresh `InMemoryStorage`. Not yet opened.
    /// - `durable`:           Already-open durable storage (SQLite or equivalent).
    /// - `owner`:             Owner credentials forwarded to `Estate::open`.
    /// - `zoom_window_low`:   Zoom window lower bound (forwarded to `EstateHandle`).
    /// - `zoom_window_high`:  Zoom window upper bound.
    /// - `now`:               Epoch milliseconds. Forwarded to the module-level
    ///                        `open_hydrating`, which stamps the v1 manifest
    ///                        defaults and seeds the HLC generator's physical time.
    ///
    /// # Errors
    ///
    /// - `HydrateError::Replication` — schema gate failed or storage error.
    /// - `HydrateError::Estate`      — Estate::open failed.
    /// - `HydrateError::AuditFeed`   — audit trail reading failed.
    /// - `HydrateError::Coordinator` — estate UUID already registered (duplicate).
    pub fn open_hydrating(
        &mut self,
        in_memory: Arc<InMemoryStorage>,
        durable: &dyn Storage,
        owner: OwnerCredentials,
        zoom_window_low: i64,
        zoom_window_high: i64,
        now: i64,
    ) -> Result<(EstateHandle, UnifiedAuditLog, MatrixTier), HydrateError> {
        let hydrated = open_hydrating(in_memory, durable, owner.clone(), now)?;

        let handle = self
            .open_estate_directly(
                hydrated.estate,
                Arc::clone(&hydrated.storage),
                zoom_window_low,
                zoom_window_high,
            )
            .map_err(|e| HydrateError::Coordinator(e.to_string()))?;
        self.recall_stores.insert(handle, hydrated.recall_store);

        // Install the rebuilt audit log and matrix tier on the coordinator so a
        // hydrated estate's `current_audit_log` reads the replayed history and
        // the matrixAware recall lane is live from the first recall.
        self.set_audit_log(&handle, hydrated.unified_log.clone());
        self.register_matrix_tier(&handle, hydrated.matrix_tier.clone());

        Ok((handle, hydrated.unified_log, hydrated.matrix_tier))
    }
}
