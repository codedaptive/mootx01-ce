//! Direct selected-surface adapter for the four typed orchestration operations.
//!
//! This is deliberately a lower-engine adapter.  It does not invoke the
//! dispatcher, tool runner, transport payloads, or rendered output.  The
//! selected estate is fixed at construction, and every operation revalidates
//! that identity before touching a lower kit.

mod selected_orchestration_lower;
mod selected_orchestration_lower_impl;
mod selected_orchestration_lower_migration_confirm;
mod selected_orchestration_lower_migration_data;
mod selected_orchestration_lower_migration_reports;
mod selected_orchestration_lower_recall;
mod selected_orchestration_lower_v2_orchestration_provider;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod adapter_helpers_tests;
#[cfg(test)]
mod branch_cap_tests;
#[cfg(test)]
mod confirm_migration_tests;
#[cfg(test)]
mod federated_search_tests;

pub use selected_orchestration_lower::SelectedOrchestrationLower;
