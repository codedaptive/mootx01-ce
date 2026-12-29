//! `EstateCoordinator::quiesce`: Quiesce an estate — stop accepting new work, keep it open.

use super::*;

impl EstateCoordinator {
    /// Quiesce an estate — stop accepting new work, keep it open.
    ///
    /// Transitions mount state from `Mounted` to `Quiesced`. Idempotent:
    /// calling on an already-quiesced estate is a no-op.
    pub fn quiesce(&mut self, handle: &EstateHandle) -> Result<(), GeniusLocusKitError> {
        if !self.registry.contains_key(handle) {
            return Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid });
        }
        if self.mount_states.get(handle) == Some(&EstateMountState::Quiesced) {
            return Ok(()); // idempotent
        }
        self.mount_states.insert(*handle, EstateMountState::Quiesced);

        // Telemetry: emit mount-state transition to quiesced.
        // Off-path: single AtomicBool::load + branch, zero allocation.
        let estate_id_str = uuid_to_str(&handle.estate_uuid);
        glk_emit!(metric_names::MOUNT_STATE_TRANSITION, 1.0, {
            let mut tags = HashMap::new();
            tags.insert("estate_id".to_string(), estate_id_str);
            tags.insert("state".to_string(), "quiesced".to_string());
            tags
        });

        Ok(())
    }
}
