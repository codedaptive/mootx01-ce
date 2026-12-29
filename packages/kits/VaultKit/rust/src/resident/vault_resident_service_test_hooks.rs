//! `VaultResidentService`'s test hooks: manual cycles, the state the timers
//! would otherwise hide, and the cycle and import hooks. Compiled for the
//! crate's unit tests and the `test-seams` feature, which `test_seams` wraps
//! for the integration tests (the twins of Swift's test hooks).

use std::sync::Arc;

use super::cycle_stage::CycleStage;
use super::import_stage::ImportStage;
use super::reconcile_report::ReconcileReport;
use super::vault_resident_service::VaultResidentService;

impl VaultResidentService {
    /// True while the service runs.
    pub(crate) fn is_running(&self) -> bool {
        self.inner.is_running()
    }

    /// The number of cycles queued behind the admitted one.
    pub(crate) fn waiting_cycle_count(&self) -> usize {
        self.inner.gate.waiting_count()
    }

    /// The number of estate-poll threads that have not returned. Each holds
    /// one reference to the service's shared state, the only references
    /// besides the service's own, until it returns.
    pub(crate) fn estate_poll_thread_count(&self) -> usize {
        Arc::strong_count(&self.inner.shared) - 1
    }

    /// Run one vault check as the watcher tick does; the zero report when
    /// stopped, when the gate closes before admission, or when the vault is
    /// unchanged.
    pub(crate) fn check_vault_now(&self) -> ReconcileReport {
        self.inner.check_vault_now()
    }

    /// Run one estate push as the estate-poll timer does; the zero report when
    /// stopped or when the gate closes before admission.
    pub(crate) fn export_estate_now(&self) -> ReconcileReport {
        self.inner.export_estate_now()
    }

    /// Set the hook each admitted cycle calls with its stage, on the cycle's
    /// thread and before its body.
    pub(crate) fn set_cycle_hook(&self, hook: Option<Arc<dyn Fn(CycleStage) + Send + Sync>>) {
        self.inner.shared.lock().cycle_hook = hook;
    }

    /// Set the hook an import calls at each `ImportStage`, on the cycle's
    /// thread.
    pub(crate) fn set_import_hook(&self, hook: Option<Arc<dyn Fn(ImportStage) + Send + Sync>>) {
        self.inner.shared.lock().import_hook = hook;
    }
}
