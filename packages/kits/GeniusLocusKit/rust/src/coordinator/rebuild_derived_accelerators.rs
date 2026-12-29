//! `EstateCoordinator::rebuild_derived_accelerators`: Synchronously refreshes storage-backed
//! estates or rebuilds bare estates in place, deterministically in `now_millis`.

use super::*;

impl EstateCoordinator {
    /// Synchronously refreshes storage-backed estates or rebuilds bare estates
    /// in place, deterministically in `now_millis`. A joined refresh at a different
    /// clock is followed by another request to the same owner until the installed
    /// tier's decay is computed at `now_millis`.
    /// Frozen handles rebuild their in-memory tier without publishing a matrix
    /// generation or flushing vector sidecars.
    /// Refuses stale or closed handles and a closed or replaced refresh worker
    /// with `EstateNotOpen`, and quiesced or draining estates with `EstateQuiesced`.
    /// Serving hosts use request_matrix_refresh and wait outside their mutex.
    pub fn rebuild_derived_accelerators(
        &mut self, handle: &EstateHandle, now_millis: i64,
    ) -> Result<(), VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        if self.storages.contains_key(handle) {
            self.rebuild_stored_accelerators(handle, now_millis)?;
        } else {
            // Bare in-memory estates have no persistence owner.
            let log = self.current_audit_log(handle)?;
            let drawers = self.estate_for_verb(handle)?.all_drawers().map_err(|e|
                VerbDispatchError::from(remap("rebuildDerivedAccelerators", &uuid_to_str(&handle.estate_uuid), e)))?;
            let times = drawers.iter().filter_map(|d| uuid::Uuid::parse_str(&d.id).ok().map(|id|
                (crate::audit::EntryUUID(id.as_u128().to_be_bytes()), d.event_time))).collect();
            let mut tier = crate::matrix::MatrixTier::full_rebuild(&log, &times);
            tier.co_occurrence_decayed = crate::matrix::MatrixTier::decayed_co_occurrence(&log, now_millis);
            tier.temporal_causality_decayed = crate::matrix::MatrixTier::rebuild_temporal_from_with_decay(
                &log, substrate_types::hlc::HLC::ZERO, &times, Some(now_millis)).temporal_causality_decayed;
            tier.decayed_as_of_ms = now_millis;
            self.register_matrix_tier(handle, tier);
        }
        // R-9 frozen rebuilds perform no writes, including sidecar flushes (S-100).
        if !self.matrix_frozen_handles.contains(handle) {
            if let Some(vs) = self.vector_stores.get(handle) { let _ = vs.flush(); }
        }
        Ok(())
    }

    fn rebuild_stored_accelerators(
        &mut self, handle: &EstateHandle, now_millis: i64,
    ) -> Result<(), VerbDispatchError> {
        const VERB: &str = "rebuildDerivedAccelerators";
        loop {
            let (_, ticket) = match self.request_matrix_refresh_for_verb(
                VERB, handle, now_millis, Default::default(), false,
            ) {
                Ok(request) => request,
                // The entry gate can refuse a drain before any worker exists.
                Err(error @ VerbDispatchError::EstateQuiesced { .. }) => return Err(error),
                Err(error) => {
                    self.require_current_matrix_worker(handle, None)?;
                    return Err(error);
                }
            };
            // The request creates the worker lazily. Keep its identity across the wait.
            let worker = self.matrix_refresh_workers.get(handle).cloned();
            match ticket.wait() {
                Ok(Some(tier)) if tier.decayed_as_of_ms == now_millis => return Ok(()),
                // A coalesced pass may use another caller's clock. Request our own decay.
                Ok(_) => continue,
                Err(error) => {
                    self.require_current_matrix_worker(handle, worker.as_ref())?;
                    return Err(remap_matrix(VERB, &uuid_to_str(&handle.estate_uuid), error).into());
                }
            }
        }
    }

    fn require_current_matrix_worker(
        &self, handle: &EstateHandle, requested: Option<&Arc<crate::matrix::MatrixRefreshWorker>>,
    ) -> Result<(), VerbDispatchError> {
        match self.matrix_refresh_workers.get(handle) {
            Some(current) if self.registry.contains_key(handle)
                && !current.is_closed()
                && requested.map_or(true, |worker| Arc::ptr_eq(current, worker)) => Ok(()),
            _ => Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid }),
        }
    }
}
