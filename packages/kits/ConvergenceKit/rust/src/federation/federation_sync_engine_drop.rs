use super::*;

/// Stops observer workers before releasing the engine's storage, without self-joining.
impl Drop for FederationSyncEngine {
    fn drop(&mut self) {
        self.stop_observers();
    }
}
