//! `ModeSessionState`'s preference writes: the coaching-cadence seam and the apply-once estate preferences.

use super::ModeSessionState;

impl ModeSessionState {
    /// Override the coaching cadence. Used by tests to trigger coaching quickly
    /// without provisioning an estate manifest entry. Sets `configured_from_estate`
    /// to true so that `Dispatcher::tools_call` skips the provisioned-config read
    /// on the first tool call — the seam takes full precedence over the estate key.
    pub fn set_coaching_calls_x(&self, value: usize) {
        let mut inner = self.inner.lock().expect("ModeSessionState lock poisoned");
        inner.coaching_calls_x = value;
        inner.set_configured_from_estate(true);
    }

    /// Apply preferences read from the estate's `modes_config` setting
    /// (`EstateCoordinator::provisioned_modes_config`). Guards itself:
    /// subsequent calls are no-ops (bit 1 = configured_from_estate).
    ///
    /// Called by `Dispatcher::tools_call` on the first tool call of the session.
    pub fn apply_preferences(&self, sticky_enabled: bool, coaching_calls: usize) {
        let mut inner = self.inner.lock().expect("ModeSessionState lock poisoned");
        if inner.configured_from_estate() {
            return;
        }
        inner.set_sticky_enabled(sticky_enabled);
        inner.coaching_calls_x = coaching_calls;
        inner.set_configured_from_estate(true);
    }

    /// Returns true if `apply_preferences` has already been called this session.
    ///
    /// Guards the apply-once pattern in `Dispatcher::tools_call`.
    pub fn is_configured_from_estate(&self) -> bool {
        let inner = self.inner.lock().expect("ModeSessionState lock poisoned");
        inner.configured_from_estate()
    }
}
