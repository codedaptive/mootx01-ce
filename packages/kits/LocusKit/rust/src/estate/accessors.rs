use super::Estate;
use crate::error::LocusKitError;
use crate::estate_types::EstateError;
use crate::manifest::ManifestValues;
use crate::node_store::NodeStore;
use ed25519_dalek::SigningKey;
use std::sync::Arc;
use uuid::Uuid;

impl Estate {
    // -----------------------------------------------------------------
    // close
    // -----------------------------------------------------------------

    /// Close the estate. After calling `close`, the estate must not be used.
    ///
    /// Today this does no work. The injected store owns the underlying
    /// connection, and closing it is the caller's responsibility once the
    /// estate is released. `close` is kept as a semantic signal for callers and
    /// as the hook for an explicit teardown, so the public surface stays stable
    /// if one is added.
    pub fn close(&self) -> Result<(), EstateError> {
        // Intentional no-op: the caller's store reference owns teardown.
        Ok(())
    }

    // -----------------------------------------------------------------
    // Manifest and identity
    // -----------------------------------------------------------------

    /// Typed snapshot of the estate manifest.
    ///
    /// Re-reads from the backing store on each call, so callers see any change
    /// made since their previous read. Callers that need a stable snapshot
    /// should bind the value.
    pub fn manifest(&self) -> Result<ManifestValues, EstateError> {
        self.store
            .read_manifest()
            .map_err(|e| EstateError::SubstrateUnavailable(e.to_string()))
    }

    /// Read the per-estate metadata entries whose keys start with `prefix`, as a
    /// sorted map (`BTreeMap`).
    ///
    /// The public, lowest-level key-value surface over the estate manifest
    /// table (spec §5.9). The substrate OWNS this durable storage; upper layers
    /// (e.g. NeuronKit's dreaming/maintenance daemons) persist their own
    /// state here THROUGH the estate's public interface rather than reaching
    /// around the substrate to a host-owned store (Interface Rules: features
    /// owned at the lowest level; data flows through public interfaces).
    ///
    /// Consumers MUST namespace their keys (e.g. `"neuronkit.dreaming.policy"`)
    /// to avoid collision with the typed v1 manifest keys in `ManifestKey`.
    /// The value round-trips verbatim and survives restarts (the manifest
    /// table is durable). The single-key read is `meta`.
    pub fn metadata(&self, prefix: &str) -> Result<std::collections::BTreeMap<String, String>, EstateError> {
        self.store.metadata(prefix).map_err(|e| EstateError::SubstrateUnavailable(e.to_string()))
    }

    /// Read one per-estate metadata value; `Ok(None)` when `key` is absent.
    ///
    /// A storage failure arrives as `EstateError::Storage` with its class;
    /// any other store failure arrives as `EstateError::SubstrateUnavailable`.
    pub fn meta(&self, key: &str) -> Result<Option<String>, EstateError> {
        self.store.get_meta(key).map_err(storage_or_substrate)
    }

    /// Write a per-estate metadata value (upsert on `key`).
    ///
    /// See `metadata` for the ownership rationale and the key-namespacing
    /// requirement. The write is durable and visible to a subsequent `meta`
    /// read, including across a restart.
    ///
    /// A storage failure arrives as `EstateError::Storage` with its class;
    /// any other store failure arrives as `EstateError::SubstrateUnavailable`.
    pub fn set_meta(&self, key: &str, value: &str) -> Result<(), EstateError> {
        self.store.set_meta(key, value).map_err(storage_or_substrate)
    }

    /// The estate's stable UUID, parsed from the manifest at open time.
    /// Identical across all opens of the same backing store, because
    /// estate identity is a property of the substrate, not the handle.
    pub fn estate_uuid(&self) -> Uuid {
        self.estate_uuid
    }

    /// Clone the identity validated and cached at open, without key store I/O.
    ///
    /// Returns `IdentityKeyUnavailable` for a non-federating or frozen open,
    /// a missing stored key, or a key whose public half mismatches the manifest.
    /// The returned `SigningKey` zeroizes its seed when dropped.
    pub fn signing_key(&self) -> Result<SigningKey, EstateError> {
        self.signing_identity.clone().map_err(|reason| EstateError::IdentityKeyUnavailable {
            estate_id: self.estate_uuid,
            reason,
        })
    }

    /// Public accessor for the estate's node store.
    /// Consumers outside LocusKit (e.g. GeniusLocusKit, VaultKit) need
    /// to resolve drawer `parent_node_id` values to display names via
    /// `NodeStore::get_node`. Returns `None` when the backing store exposes
    /// no `Storage` handle to build a node store over.
    pub fn node_store(&self) -> Option<&Arc<NodeStore>> {
        self.node_store.as_ref()
    }
}

fn storage_or_substrate(error: LocusKitError) -> EstateError {
    match error {
        LocusKitError::Storage(e) => EstateError::Storage(e),
        other => EstateError::SubstrateUnavailable(other.to_string()),
    }
}
