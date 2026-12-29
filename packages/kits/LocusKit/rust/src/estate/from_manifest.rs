// One function of 138 lines (Estate::from_manifest); it stays whole under the small-files conversion's no-logic-change rule.

use super::{Estate, IdentityPosture};
use crate::drawer_store::DrawerStore;
use crate::estate_identity_key_store::{
    EstateIdentityKeyStore, FileEstateIdentityKeyStore, InMemoryEstateIdentityKeyStore,
};
use crate::estate_types::{EstateError, IdentityKeyUnavailableReason};
use crate::manifest::{ManifestKey, ManifestValues};
use crate::node_store::NodeStore;
use ed25519_dalek::SigningKey;
use getrandom::SysRng;
use rand_core::UnwrapErr;
use std::sync::Arc;
use uuid::Uuid;

impl Estate {
    // -----------------------------------------------------------------
    // Internals
    // -----------------------------------------------------------------

    /// Construct an `Estate` around an already-validated manifest.
    /// Parses `manifest.estate_uuid` into a `Uuid`, returning
    /// `ManifestMismatch` if the stored value is not a valid UUID
    /// string. Internal so callers always go through `open` / `create`.
    /// Establishes and caches the federating signing identity outside the
    /// manifest: load and validate, adopt an orphan key, or exclusively store
    /// a new key before writing its public half. Never re-mints a manifest
    /// identity, and skips custody entirely for frozen or non-federating opens.
    pub(super) fn from_manifest(
        store: Arc<dyn DrawerStore>,
        manifest: ManifestValues,
        identity_posture: IdentityPosture,
        frozen: bool,
    ) -> Result<Estate, EstateError> {
        let uuid =
            Uuid::parse_str(&manifest.estate_uuid).map_err(|_| EstateError::ManifestMismatch {
                key: ManifestKey::EstateUUID.as_str().to_string(),
                found: manifest.estate_uuid.clone(),
                expected: "<valid UUID string>".to_string(),
            })?;
        // Private seeds belong to the identity store, never manifest.value.
        // Key generation, like estate UUID creation, is intentionally random.
        let signing_identity = if frozen || matches!(&identity_posture, IdentityPosture::Off) {
            Err(IdentityKeyUnavailableReason::NotFederating)
        } else {
            use base64::Engine;
            let key_store: Arc<dyn EstateIdentityKeyStore> = match identity_posture {
                IdentityPosture::FederatingWithStore(key_store) => key_store,
                IdentityPosture::Federating { identity_folder } => {
                    let in_memory = store.storage().is_some_and(|storage| {
                        matches!(&storage.configuration().backend, persistence_kit::BackendConfiguration::InMemory)
                    });
                    if in_memory {
                        Arc::new(InMemoryEstateIdentityKeyStore::new())
                    } else {
                        Arc::new(FileEstateIdentityKeyStore::new(
                            identity_folder.ok_or(EstateError::IdentityFolderRequired)?
                        ))
                    }
                }
                IdentityPosture::Off => unreachable!("Off skips identity custody"),
            };
            let b64 = base64::engine::general_purpose::STANDARD;
            let loaded = key_store.load_private_key(uuid)?;
            if let Some(manifest_public_key) = manifest.ed25519_public_key.as_ref() {
                match loaded {
                    None => Err(IdentityKeyUnavailableReason::Absent),
                    Some(key) => {
                        let stored_public_key = b64.encode(key.verifying_key().as_bytes());
                        if stored_public_key == *manifest_public_key {
                            Ok(key)
                        } else {
                            Err(IdentityKeyUnavailableReason::Mismatch {
                                manifest_public_key: manifest_public_key.clone(),
                                stored_public_key,
                            })
                        }
                    }
                }
            } else {
                let key = match loaded {
                    Some(key) => key,
                    None => {
                        let candidate = SigningKey::generate(&mut UnwrapErr(SysRng));
                        match key_store.store_private_key(&candidate, uuid) {
                            Ok(()) => candidate,
                            Err(EstateError::IdentityKeyExists { .. }) => {
                                key_store.load_private_key(uuid)?.ok_or(
                                    EstateError::IdentityKeyUnavailable {
                                        estate_id: uuid,
                                        reason: IdentityKeyUnavailableReason::Absent,
                                    }
                                )?
                            }
                            Err(error) => return Err(error),
                        }
                    }
                };
                // The key is durable before its public identity is published.
                // A failed manifest write leaves an orphan to adopt next time.
                let public_key = b64.encode(key.verifying_key().as_bytes());
                store.set_meta(ManifestKey::Ed25519PublicKey.as_str(), &public_key)
                    .map_err(|e| EstateError::SubstrateUnavailable(e.to_string()))?;
                Ok(key)
            }
        };
        // Backfill the per-container OR aggregate from the active drawer set
        // so it covers every active row and is therefore sound to prune
        // against (spec § 11.5). One full scan at open.
        // On a fresh estate (create) this is a cheap no-op: no drawers yet.
        // `now` is sourced from the manifest's `last_modified` row rather than
        // a system clock, honouring the deterministic-engine rule: the
        // aggregate's update stamp is reproducible from on-disk state.
        let frozen_fingerprints = if frozen {
            let build = || -> Result<_, crate::error::LocusKitError> {
                let active: Vec<_> = store.all_drawers_bounded_projected(None)?
                    .into_iter().filter(|d| d.tombstoned_at.is_none()).collect();
                let ids: Vec<_> = active.iter().map(|d| d.parent_node_id.clone()).collect();
                let names = store.resolve_node_names(&ids)?;
                let memory: Arc<dyn persistence_kit::Storage> = Arc::new(
                    persistence_kit::inmemory::InMemoryStorage::with_estate(uuid));
                let fingerprints = crate::container_fingerprint_store::ContainerFingerprintStore::new(memory)?;
                fingerprints.rebuild_all(&active, &names, manifest.last_modified)?;
                Ok(Arc::new(fingerprints))
            };
            Some(build().map_err(|e| EstateError::SubstrateUnavailable(e.to_string()))?)
        } else {
            store.rebuild_container_fingerprints(manifest.last_modified)
                .map_err(|e| EstateError::SubstrateUnavailable(e.to_string()))?;
            None
        };
        // Construct NodeStore from the same storage that backs the DrawerStore.
        // The `storage()` trait method returns the underlying Storage so NodeStore
        // shares the same connection.
        let node_store = store.storage().map(|s| Arc::new(NodeStore::new(s, None)));
        // seed root node. create_root is idempotent — returns
        // existing root if already seeded.
        if let Some(ref ns) = node_store {
            if frozen {
                if ns.root_node().map_err(|e| EstateError::SubstrateUnavailable(e.to_string()))?.is_none() {
                    return Err(EstateError::SubstrateUnavailable("frozen estate has no root node".into()));
                }
            } else {
                ns.create_root("Estate", manifest.last_modified)
                    .map_err(|e| EstateError::SubstrateUnavailable(e.to_string()))?;
            }
        }
        Ok(Estate {
            store,
            node_store,
            frozen_fingerprints,
            estate_uuid: uuid,
            signing_identity,
            #[cfg(any(test, feature = "test-seams"))]
            test_force_internal_read_error: std::sync::Arc::new(
                std::sync::atomic::AtomicU8::new(0),
            ),
            #[cfg(any(test, feature = "test-seams"))]
            test_force_orphan_seal_error: std::sync::Arc::new(
                std::sync::atomic::AtomicBool::new(false),
            ),
        })
    }
}
