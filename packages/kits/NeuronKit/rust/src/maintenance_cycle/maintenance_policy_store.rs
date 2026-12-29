// maintenance_cycle/maintenance_policy_store.rs
//
// The `MaintenancePolicyStore` trait.

use super::{MaintenancePolicy, MaintenanceDaemonState};

/// Persistence seam for the maintenance policy (estate-manifest meta keys,
/// NEURONKIT_SPEC § 10.1).
///
/// The daemon never touches the manifest directly (B-1). It loads and
/// saves the policy through this trait.
pub trait MaintenancePolicyStore {
    /// Load the persisted policy, or `None` if none has been saved (the
    /// daemon then falls back to `MaintenancePolicy::default()`).
    fn load_policy(&self) -> Option<MaintenancePolicy>;

    /// Persist the policy. Subsequent `load_policy()` calls return it.
    fn save_policy(&mut self, policy: MaintenancePolicy);

    /// Load the persisted daemon cycle state, or `None` if none has been saved.
    /// Loaded once at governor construction so a restart continues from the prior
    /// run's idempotency/cycle memory. Default: no state persisted.
    fn load_daemon_state(&self) -> Option<MaintenanceDaemonState> {
        None
    }

    /// Persist the daemon cycle state. The governor calls this after each cycle.
    /// Default: discard (in-memory only); the manifest-backed store overrides it.
    fn save_daemon_state(&mut self, _state: MaintenanceDaemonState) {}
}
