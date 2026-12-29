// maintenance_cycle/in_memory_maintenance_policy_store.rs
//
// The `InMemoryMaintenancePolicyStore` struct.

use super::MaintenancePolicy;

/// In-memory `MaintenancePolicyStore` for tests and for hosts that do not
/// persist policy across process restarts.
#[derive(Clone, Debug, Default)]
pub struct InMemoryMaintenancePolicyStore {
    pub(super) stored: Option<MaintenancePolicy>,
}
