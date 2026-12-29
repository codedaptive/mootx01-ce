//! `EstateCoordinator::register_sync_engine`: Register a sync engine for the given estate handle.

use super::*;

impl EstateCoordinator {
    /// Register a sync engine for the given estate handle.
    ///
    /// Replaces any registered engine + label for the handle. Call
    /// after `open` to wire a ConvergenceKit backend. The engine's `state()`
    /// method is read lazily on each `sync_state_token` call — GLK does not
    /// drive the engine's enable/disable/push/pull lifecycle.
    ///
    /// Callers that want local-only behaviour need NOT call this. When no engine
    /// is registered, `sync_state_token` returns `"local-only"`.
    ///
    /// - `engine`: Concrete sync engine implementing `SyncEngine` (boxed).
    /// - `backend_name`: Human-readable label: `"none"`, `"cloudkit"`, or
    ///   `"federation"`. Callers supply this because trait objects cannot recover
    ///   the concrete type name from `Box<dyn SyncEngine>`.
    ///
    /// Returns `Err(EstateNotOpen)` if the handle is not in the registry.
    pub fn register_sync_engine(
        &mut self,
        handle: &EstateHandle,
        engine: Box<dyn SyncEngine>,
        backend_name: &str,
    ) -> Result<(), GeniusLocusKitError> {
        if !self.registry.contains_key(handle) {
            return Err(GeniusLocusKitError::EstateNotOpen {
                estate_uuid: handle.estate_uuid,
            });
        }
        self.sync_engines.insert(
            *handle,
            SyncEngineEntry { engine, backend_name: backend_name.to_string() },
        );
        Ok(())
    }
}
