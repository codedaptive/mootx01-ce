use super::{Estate, IdentityPosture};
use crate::drawer_store::DrawerStore;
use crate::estate_types::{EstateError, OwnerCredentials};
use crate::manifest::{ManifestKey, ManifestValues};
use std::sync::Arc;

impl Estate {
    // -----------------------------------------------------------------
    // create
    // -----------------------------------------------------------------

    /// Create a new estate backed by `store`, seeding it with the
    /// supplied manifest values. Callers can use `create` on a fresh
    /// store; the concrete impl is expected to open the schema
    /// idempotently and write the v1 manifest defaults so that
    /// `read_manifest` returns a populated value immediately after the
    /// constructor.
    ///
    /// `owner_identifier` is always written from `owner`.
    /// `estate_name` is written from `initial_values.estate_name`
    /// when supplied and non-empty; other manifest fields keep their
    /// v1 defaults.
    ///
    /// # Errors
    /// - `EstateError::EmptyOwnerIdentifier` if the owner identifier
    ///   is empty.
    /// - `EstateError::SubstrateUnavailable(_)` if a store write or
    ///   the post-create manifest read fails.
    /// - `EstateError::ManifestMismatch` if the freshly-read manifest
    ///   carries an unparseable `estate_uuid`.
    pub fn create(
        store: Arc<dyn DrawerStore>,
        owner: OwnerCredentials,
        initial_values: Option<&ManifestValues>,
    ) -> Result<Estate, EstateError> {
        if owner.owner_identifier.is_empty() {
            return Err(EstateError::EmptyOwnerIdentifier);
        }
        // Always stamp the owner identifier; the concrete store writes
        // a default sentinel at first open which this overrides.
        store
            .set_meta(
                ManifestKey::OwnerIdentifier.as_str(),
                &owner.owner_identifier,
            )
            .map_err(|e| EstateError::SubstrateUnavailable(e.to_string()))?;
        if let Some(values) = initial_values {
            if !values.estate_name.is_empty() {
                store
                    .set_meta(ManifestKey::EstateName.as_str(), &values.estate_name)
                    .map_err(|e| EstateError::SubstrateUnavailable(e.to_string()))?;
            }
        }
        let manifest = store
            .read_manifest()
            .map_err(|e| EstateError::SubstrateUnavailable(e.to_string()))?;
        // Create never mints the federation identity; the open that follows
        // decides, per `open_with_federation`.
        Estate::from_manifest(store, manifest, IdentityPosture::Off, false)
    }
}
