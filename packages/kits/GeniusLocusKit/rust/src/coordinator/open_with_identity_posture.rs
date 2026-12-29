//! `EstateCoordinator::open_with_identity_posture`.

use super::*;

impl EstateCoordinator {
    pub(super) fn open_with_identity_posture(
        &mut self, store: Arc<dyn DrawerStore>, owner: OwnerCredentials,
        zoom_window_low: i64, zoom_window_high: i64, posture: IdentityPosture, frozen: bool,
    ) -> Result<EstateHandle, GeniusLocusKitError> {
        // Start the one-time FDC load before the open's own work (SPEC B-1a;
        // rationale in `first_capture_warmup`). A later open adds nothing.
        crate::first_capture_warmup::start_once();
        // Capture the underlying Storage before Estate::open moves the
        // DrawerStore Arc. Used below for auto-registering the substrate
        // topology provider (node-tree integrity, NT-G1).
        let topology_storage = store.storage();
        // Install GLK's acceptance source before Estate::open's first fact
        // read (R-305). A store with no storage keeps the trait default.
        if let Some(storage) = &topology_storage {
            store.install_fact_derivation_acceptance_source(Some(Arc::new(
                crate::glk_fact_derivation_acceptance_source::GlkFactDerivationAcceptanceSource::new(Arc::clone(storage)))));
        }
        let recall_store = Arc::clone(&store);
        let estate = Estate::open_with_policy(store, owner, posture, frozen).map_err(|e| match e {
            locus_kit::estate_types::EstateError::IdentityFolderRequired => GeniusLocusKitError::IdentityFolderRequired,
            other => GeniusLocusKitError::EstateOpenFailed { detail: other.to_string() },
        })?;
        // Attach GLK's own source-store declarations that the estate already
        // records (no DDL, no write; a frozen open too), for every kind, so a
        // reopened estate's derivation, worker, payload, canonical value and
        // preference reads are declared on this storage instance (S-205 item 5,
        // S-225). A new estate records none yet; provision opens them.
        if let Some(storage) = &topology_storage {
            crate::hydration::attach_recorded_source_store_schemas(storage.as_ref())
                .map_err(|e| GeniusLocusKitError::EstateOpenFailed { detail: e.to_string() })?;
        }
        let estate_uuid: EstateUuid = estate.estate_uuid().into_bytes();
        let handle = EstateHandle::new(estate_uuid, zoom_window_low, zoom_window_high)?;
        // Duplicate detection is keyed by estate UUID ALONE, not the full
        // handle. The handle's Eq/Hash include the caller-supplied zoom window,
        // so `contains_key(&handle)` would let the same backing estate be opened
        // a second time under a different window — two registry entries for one
        // UUID, each overlapping a different lattice region in fan-out. Estate
        // UUIDs are immutable (spec §7.7), so any repeat UUID is the same store.
        if self.registry.keys().any(|h| h.estate_uuid == estate_uuid) {
            return Err(GeniusLocusKitError::DuplicateEstate { estate_uuid });
        }
        self.registry.insert(handle, estate);
        self.estate_open_flags.insert(handle, Arc::new(std::sync::atomic::AtomicBool::new(true)));
        // A fresh derived-rebuild span generation for this open: a span token
        // issued before it (a run that outlived the last close) cannot close
        // a span of this open.
        self.assign_derived_rebuild_generation(&handle);
        if frozen { self.matrix_frozen_handles.insert(handle); }
        self.recall_stores.insert(handle, recall_store);
        let grant_storage: Arc<dyn Storage> = Arc::new(
            InMemoryStorage::with_estate(Uuid::from_bytes(estate_uuid))
        );
        let grant_store = GrantStore::existing(grant_storage)
            .expect("GrantStore::existing with a fresh InMemoryStorage must not fail");
        self.grant_stores.insert(handle, grant_store);
        self.scope_vaults.insert(handle, ScopeKeyVault::new());
        // Mark the estate mounted.
        self.mount_states.insert(handle, EstateMountState::Mounted);
        // Auto-register substrate-native topology provider (node-tree integrity,
        // NT-G1). Wraps the estate's NodeStore so NodeTreeNative recall
        // works without a host-supplied provider.
        if let Some(storage) = topology_storage {
            // Retain the Storage arc for the storage-keyed accelerators (see
            // `storages`). Stored alongside the topology provider so both can
            // share the same Arc without a second clone.
            self.storages.insert(handle, Arc::clone(&storage));
            let ns = Arc::new(locus_kit::node_store::NodeStore::new(storage, None));
            self.node_stores.insert(handle, Arc::clone(&ns));
            let adapter = Arc::new(
                crate::substrate_node_topology_provider::SubstrateNodeTopologyProvider::new(ns),
            );
            self.node_topology_providers.insert(handle, adapter);
        }
        // Mint an empty unified audit log for the estate. The log starts empty so a
        // verify pass before any feed reports a clean, zero-entry chain. Only
        // `set_audit_log` (the hydrate-on-launch path) overwrites this entry; the
        // audit-read verbs build a transient log per call (see the `audit_logs` field doc).
        self.audit_logs.insert(handle, crate::audit::UnifiedAuditLog::new());

        // Telemetry: emit mount-state transition to mounted.
        // The glk_emit! macro evaluates its argument only when monitoring is enabled.
        // Off-path: single AtomicBool::load + branch, zero allocation.
        let estate_id_str = uuid_to_str(&estate_uuid);
        glk_emit!(metric_names::MOUNT_STATE_TRANSITION, 1.0, {
            let mut tags = HashMap::new();
            tags.insert("estate_id".to_string(), estate_id_str.clone());
            tags.insert("state".to_string(), "mounted".to_string());
            tags
        });

        // Telemetry: every admission emits an initial noun_count=0 snapshot for
        // the estate. The value is the constant 0, not a count read from the
        // store.
        glk_emit!(metric_names::NOUN_COUNT, 0.0, {
            let mut tags = HashMap::new();
            tags.insert("estate_id".to_string(), estate_id_str);
            tags
        });

        Ok(handle)
    }
}
