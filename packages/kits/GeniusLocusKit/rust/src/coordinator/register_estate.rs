//! `EstateCoordinator::register_estate`: Crate-internal method to register an already-opened
//! `Estate` and initialise its grant store and scope vault entries.

use super::*;

impl EstateCoordinator {
    /// Crate-internal method to register an already-opened `Estate` and
    /// initialise its grant store and scope vault entries.
    ///
    /// Used by `hydration::EstateCoordinator::open_estate_directly` so the
    /// hydrated estate is registered identically to one opened via `open`.
    pub(crate) fn register_estate(&mut self, handle: EstateHandle, estate: Estate) {
        // The hydrate path admits here, not through `open_with_policy`, so it
        // starts the once-per-process FDC warm-up too (SPEC B-1a).
        crate::first_capture_warmup::start_once();
        self.registry.insert(handle, estate);
        self.estate_open_flags.insert(handle, Arc::new(std::sync::atomic::AtomicBool::new(true)));
        // A fresh derived-rebuild span generation, as `open_with_policy` assigns.
        self.assign_derived_rebuild_generation(&handle);
        let grant_storage: Arc<dyn Storage> = Arc::new(
            InMemoryStorage::with_estate(Uuid::from_bytes(handle.estate_uuid))
        );
        let grant_store = GrantStore::existing(grant_storage)
            .expect("GrantStore::existing with a fresh InMemoryStorage must not fail");
        self.grant_stores.insert(handle, grant_store);
        self.scope_vaults.insert(handle, ScopeKeyVault::new());
        // Mark the estate mounted so mount_state queries work on hydrated estates too.
        self.mount_states.insert(handle, EstateMountState::Mounted);
        // Mint an empty audit log; the hydration path installs the rebuilt log
        // via `set_audit_log` after replaying the durable audit trail.
        self.audit_logs.insert(handle, crate::audit::UnifiedAuditLog::new());
    }
}
