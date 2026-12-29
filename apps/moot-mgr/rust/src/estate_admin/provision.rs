// `EstateAdmin::provision`: create and mount a new estate from a validated admin request.

use std::path::Path;
use std::sync::Arc;

// The untrained RandomIndexing-only default recall ensemble lives in the
// providers crate, which constructs the concrete provider. moot-mgr passes it
// to provision explicitly because Rust has no default arguments.
use corpus_kit_providers::default_ensemble;
use genius_locus_kit::estate_catalog::EstateCatalog;
use genius_locus_kit::{EstateMountState, EstateProvisionParams};
use locus_kit::estate_types::OwnerCredentials;

use super::raw_values::{kind_raw, mount_state_raw, parse_kind, parse_sync_mode, uuid_string};
use super::{glk_error_reason, AdminError, EstateAdmin, Provenance};
use crate::admin_payloads::{EstateAdminRequest, EstateAdminResult, EstateBackendKind};

impl EstateAdmin {
    /// Provision a new estate from a validated admin request.
    ///
    /// `now` is the provision instant in epoch seconds (the caller owns the clock); it
    /// stamps the new estate's manifest timestamps.
    pub fn provision(
        &mut self,
        request: &EstateAdminRequest,
        now: i64,
    ) -> Result<EstateAdminResult, AdminError> {
        // Validate scalar fields and enums BEFORE creating any storage so a bad
        // request never leaves an orphan store on disk.
        if request.estate_name.is_empty() {
            return Err(AdminError::InvalidRequest {
                detail: "estateName must not be empty".to_string(),
            });
        }
        if request.owner.is_empty() {
            return Err(AdminError::InvalidRequest {
                detail: "owner must not be empty".to_string(),
            });
        }
        let kind = parse_kind(&request.kind).ok_or_else(|| AdminError::InvalidRequest {
            detail: format!("unknown kind '{}'", request.kind),
        })?;
        let backend = EstateBackendKind::from_raw(&request.backend).ok_or_else(|| {
            AdminError::InvalidRequest {
                detail: format!("unknown backend '{}'", request.backend),
            }
        })?;
        let sync_mode = parse_sync_mode(&request.sync_mode).ok_or_else(|| {
            AdminError::InvalidRequest {
                detail: format!("unknown syncMode '{}'", request.sync_mode),
            }
        })?;
        if request.zoom_window_low > request.zoom_window_high {
            return Err(AdminError::InvalidRequest {
                detail: format!(
                    "zoomWindowLow ({}) must be <= zoomWindowHigh ({})",
                    request.zoom_window_low, request.zoom_window_high
                ),
            });
        }
        if backend == EstateBackendKind::Sqlite {
            EstateCatalog::refuse_inside_install_tree(Path::new(&self.estates_directory))
                .map_err(|refusal| AdminError::InsideInstallTree { refusal })?;
        }

        let estate_id = uuid::Uuid::new_v4();
        let (new_database, store, storage) = self.make_storage(backend, estate_id, now)?;
        let owner = OwnerCredentials::new(&request.owner);
        let params = EstateProvisionParams {
            estate_name: request.estate_name.clone(),
            kind,
            zoom_window_low: request.zoom_window_low,
            zoom_window_high: request.zoom_window_high,
            framework_profile: request.framework_profile.clone(),
            sync_mode,
            // Production uses Durable; in-module tests pass Ephemeral through
            // `with_lifetime` so provisioning writes no durable identity.
            lifetime: self.lifetime,
        };

        // Provision with corpus. The coordinator creates → opens → wires
        // sub-stores (Corpus + VectorStore for GLK; Corpus for CorpusOnly) and
        // registers the Corpus so the BM25 + dense vector recall lanes (Lane D)
        // are lit.
        // `default_ensemble()` supplies an untrained RandomIndexing model.
        // moot-mgr passes the default explicitly because Rust has no default
        // arguments. Learned model-weight embedding providers are not wired here.
        // GLK owns the independent wing LSA bases, separate from this
        // estate-wide default.
        let handle = self
            .coordinator
            .provision(
                new_database,
                Arc::clone(&store),
                Arc::clone(&storage),
                None,
                owner,
                params,
                default_ensemble(),
            )
            .map_err(|e| AdminError::EngineFailure {
                reason: glk_error_reason(&e),
            })?;
        // `provision` takes an `Arc::clone` of `store`, so the coordinator holds its own
        // reference. We keep `storage` for the cache-introspection seam. The `drop(store)`
        // below releases our DrawerStore Arc; the coordinator owns the live one.
        drop(store);

        let uuid = uuid_string(&handle);
        let state = self
            .coordinator
            .mount_state(&handle)
            .unwrap_or(EstateMountState::Mounted);
        self.hosted.insert(
            uuid.clone(),
            Provenance {
                handle,
                storage,
                kind,
                backend,
                estate_name: request.estate_name.clone(),
            },
        );

        Ok(EstateAdminResult {
            ok: true,
            detail: format!(
                "provisioned {} estate '{}'",
                kind_raw(kind),
                request.estate_name
            ),
            estate_uuid: Some(uuid),
            mount_state: Some(mount_state_raw(state).to_string()),
        })
    }
}
