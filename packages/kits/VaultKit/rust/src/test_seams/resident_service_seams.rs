//! `ResidentServiceSeams`: the resident service's test hooks, for the
//! integration tests.

use std::sync::Arc;

use crate::resident::cycle_stage::CycleStage;
use crate::resident::import_stage::ImportStage;
use crate::resident::reconcile_report::ReconcileReport;
use crate::resident::vault_resident_service::VaultResidentService;

/// The `VaultResidentService` test hooks (vault_resident_service_test_hooks.rs),
/// as methods an integration test calls on the service. Each forwards to the
/// crate-internal method of the same name.
pub trait ResidentServiceSeams {
    /// True while the service runs.
    fn is_running(&self) -> bool;
    /// The number of cycles queued behind the admitted one.
    fn waiting_cycle_count(&self) -> usize;
    /// The number of estate-poll threads that have not returned.
    fn estate_poll_thread_count(&self) -> usize;
    /// Run one vault check as the watcher tick does.
    fn check_vault_now(&self) -> ReconcileReport;
    /// Run one estate push as the estate-poll timer does.
    fn export_estate_now(&self) -> ReconcileReport;
    /// Set the hook each admitted cycle calls with its stage.
    fn set_cycle_hook(&self, hook: Option<Arc<dyn Fn(CycleStage) + Send + Sync>>);
    /// Set the hook an import calls at each `ImportStage`.
    fn set_import_hook(&self, hook: Option<Arc<dyn Fn(ImportStage) + Send + Sync>>);
}

impl ResidentServiceSeams for VaultResidentService {
    fn is_running(&self) -> bool {
        VaultResidentService::is_running(self)
    }

    fn waiting_cycle_count(&self) -> usize {
        VaultResidentService::waiting_cycle_count(self)
    }

    fn estate_poll_thread_count(&self) -> usize {
        VaultResidentService::estate_poll_thread_count(self)
    }

    fn check_vault_now(&self) -> ReconcileReport {
        VaultResidentService::check_vault_now(self)
    }

    fn export_estate_now(&self) -> ReconcileReport {
        VaultResidentService::export_estate_now(self)
    }

    fn set_cycle_hook(&self, hook: Option<Arc<dyn Fn(CycleStage) + Send + Sync>>) {
        VaultResidentService::set_cycle_hook(self, hook);
    }

    fn set_import_hook(&self, hook: Option<Arc<dyn Fn(ImportStage) + Send + Sync>>) {
        VaultResidentService::set_import_hook(self, hook);
    }
}
