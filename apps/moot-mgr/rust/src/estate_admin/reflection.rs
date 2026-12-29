// `EstateAdmin`'s read reflection and introspection seams: the hosted-estates payload, the
// cache and corpus probes, coordinator access and handle lookup.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{EstateCoordinator, EstateMountState};

use super::raw_values::{kind_raw, mount_state_raw};
use super::{AdminError, EstateAdmin};
use crate::admin_payloads::{EstateAdminEntry, EstateAdminPayload};

impl EstateAdmin {
    /// Snapshot the hosted estates for the read plane's Estates view. One entry
    /// per hosted estate, sorted by UUID so the wire output is byte-stable.
    pub fn payload(&self) -> EstateAdminPayload {
        let mut entries: Vec<EstateAdminEntry> = self
            .hosted
            .iter()
            .map(|(uuid, prov)| {
                let state = self
                    .coordinator
                    .mount_state(&prov.handle)
                    .unwrap_or(EstateMountState::Mounted);
                EstateAdminEntry {
                    estate_uuid: uuid.clone(),
                    estate_name: prov.estate_name.clone(),
                    kind: kind_raw(prov.kind).to_string(),
                    backend: prov.backend.raw_value().to_string(),
                    mount_state: mount_state_raw(state).to_string(),
                    duty_state: None,
                }
            })
            .collect();
        entries.sort_by(|a, b| a.estate_uuid.cmp(&b.estate_uuid));
        EstateAdminPayload { hosted: entries }
    }

    // MARK: - Introspection seams

    /// Whether a hosted estate's backing storage is running the hot cache —
    /// i.e. it was constructed with `cache_config.enabled` true, which makes its
    /// `row_store()` a `CachingRowStore`. Returns `None` for an unknown UUID.
    /// The introspection seam tests reach through.
    ///
    /// The Rust `RowStore` trait exposes no downcast, so the host asserts on the
    /// resolved `cache_config.enabled` carried by the storage's own configuration
    /// — the exact flag PersistenceKit's `Storage::row_store` branches on to wrap
    /// the bare row store in `CachingRowStore` (see `inmemory.rs` / `sqlite.rs`).
    /// The behavioural CachingRowStore wrap itself is conformance-gated inside
    /// PersistenceKit (`cache_wiring_tests`); here the host proves it threaded the
    /// cache-on config through to the storage the estate opened over.
    pub fn backing_storage_is_caching(&self, uuid: &str) -> Option<bool> {
        self.hosted
            .get(uuid)
            .map(|prov| prov.storage.configuration().cache_config.enabled)
    }

    /// Whether a hosted estate has a Corpus registered — i.e. it was constructed
    /// via the provision-with-corpus path, not `open`. Returns `None` for an
    /// unknown UUID. The introspection seam tests reach through.
    pub fn backing_estate_has_corpus(&self, uuid: &str) -> Option<bool> {
        self.hosted
            .get(uuid)
            .map(|prov| self.coordinator.has_corpus(&prov.handle))
    }

    /// Immutable access to the owned coordinator, for the in-process read
    /// reflection and the BM25 proof (a `recall_scored` call against the
    /// provisioned estate).
    pub fn coordinator(&self) -> &EstateCoordinator {
        &self.coordinator
    }

    /// Mutable access to the owned coordinator, for the in-process capture +
    /// drain pump the BM25 proof drives (a `capture_with_mode` followed by
    /// `await_encode_drain`). Production callers reach the substrate only through
    /// the gated control surface; this is the in-process seam.
    pub fn coordinator_mut(&mut self) -> &mut EstateCoordinator {
        &mut self.coordinator
    }

    /// Resolve a hosted estate's handle by UUID string, or error.
    pub fn handle_for(&self, uuid: &str) -> Result<EstateHandle, AdminError> {
        self.hosted
            .get(uuid)
            .map(|p| p.handle)
            .ok_or_else(|| AdminError::UnknownEstate {
                uuid: uuid.to_string(),
            })
    }
}
