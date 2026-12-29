//! `EstateCoordinator::drain`: Drain an estate — wait for in-flight work, then quiesce.

use super::*;

impl EstateCoordinator {
    /// Drain an estate — wait for in-flight work, then quiesce.
    ///
    /// Transitions mount state to `Draining`, then immediately to `Quiesced`.
    /// The Rust coordinator is synchronous; there is no async queue to drain.
    /// The state transitions let callers observe `Draining` then `Quiesced`.
    /// Flushes the vector sidecar best-effort unless the estate was opened frozen.
    pub fn drain(&mut self, handle: &EstateHandle) -> Result<(), GeniusLocusKitError> {
        if !self.registry.contains_key(handle) {
            return Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid });
        }
        self.mount_states.insert(*handle, EstateMountState::Draining);

        // Telemetry: emit mount-state transition to draining.
        // Off-path: single AtomicBool::load + branch, zero allocation.
        let estate_id_str = uuid_to_str(&handle.estate_uuid);
        glk_emit!(metric_names::MOUNT_STATE_TRANSITION, 1.0, {
            let mut tags = HashMap::new();
            tags.insert("estate_id".to_string(), estate_id_str.clone());
            tags.insert("state".to_string(), "draining".to_string());
            tags
        });

        // The Rust coordinator is synchronous — all in-flight work is complete at this
        // point by definition. Transition directly to Quiesced.
        self.mount_states.insert(*handle, EstateMountState::Quiesced);

        // In-flight work has settled — unless the estate was opened frozen, flush
        // the dense vector store's resident-array sidecar best-effort so a cold
        // restart loads it instead of rebuilding from a full table scan.
        if !self.matrix_frozen_handles.contains(handle) {
            if let Some(vs) = self.vector_stores.get(handle) {
                let _ = vs.flush();
            }
        }

        // Telemetry: emit mount-state transition to quiesced after drain.
        glk_emit!(metric_names::MOUNT_STATE_TRANSITION, 1.0, {
            let mut tags = HashMap::new();
            tags.insert("estate_id".to_string(), estate_id_str);
            tags.insert("state".to_string(), "quiesced".to_string());
            tags
        });

        Ok(())
    }
}
