use super::{Estate, IdentityPosture, EXPECTED_BITMAP_LAYOUT_VERSION};
use crate::drawer_store::DrawerStore;
use crate::estate_types::{EstateError, OwnerCredentials};
use crate::manifest::ManifestKey;
use std::sync::Arc;

impl Estate {
    // -----------------------------------------------------------------
    // open
    // -----------------------------------------------------------------

    /// Open an existing estate backed by `store`.
    ///
    /// Validates that the manifest's `bitmap_layout_version` matches
    /// the kit's `EXPECTED_BITMAP_LAYOUT_VERSION`. Returns
    /// `EstateError::ManifestMismatch` if the stored layout version is
    /// unrecognised — the kit refuses to read a database written by a
    /// future schema whose bitmap bit positions may have shifted.
    ///
    /// # Parameters
    /// - `store`: an already-constructed `DrawerStore` impl. The
    ///   caller owns its lifecycle.
    /// - `owner`: credentials identifying the opening party. The
    ///   substrate only validates that `owner_identifier` is
    ///   non-empty.
    ///
    /// # Errors
    /// - `EstateError::EmptyOwnerIdentifier` if the owner identifier
    ///   is empty (raised before any store call).
    /// - `EstateError::SubstrateUnavailable(_)` if the manifest cannot
    ///   be read.
    /// - `EstateError::ManifestMismatch` if the bitmap layout version
    ///   is incompatible, or `estate_uuid` does not parse as a UUID.
    ///
    /// Opens with `IdentityPosture::Off`, without any identity key store calls.
    /// Use `open_with_federation` to supply the posture explicitly.
    pub fn open(
        store: Arc<dyn DrawerStore>,
        owner: OwnerCredentials,
    ) -> Result<Estate, EstateError> {
        Estate::open_with_federation(store, owner, IdentityPosture::Off)
    }

    /// Open with an explicit signing-identity posture.
    ///
    /// A first federating open adopts an existing stored key, or stores a new
    /// key before publishing its public half in the manifest. A manifest identity
    /// with a missing or mismatched key opens without signing capability; a
    /// refused or unreadable key-store entry fails the open. `Off` never contacts
    /// the key store. See `IdentityPosture` for backend selection and folder rules.
    pub fn open_with_federation(
        store: Arc<dyn DrawerStore>,
        owner: OwnerCredentials,
        identity_posture: IdentityPosture,
    ) -> Result<Estate, EstateError> {
        Self::open_with_policy(store, owner, identity_posture, false)
    }

    /// Open without persistent maintenance when serving a frozen snapshot.
    ///
    /// A frozen open also skips identity custody entirely, even when the posture
    /// requests federation, and `signing_key` returns `NotFederating`.
    pub fn open_with_policy(
        store: Arc<dyn DrawerStore>,
        owner: OwnerCredentials,
        identity_posture: IdentityPosture,
        frozen: bool,
    ) -> Result<Estate, EstateError> {
        if owner.owner_identifier.is_empty() {
            return Err(EstateError::EmptyOwnerIdentifier);
        }
        let manifest = store
            .read_manifest()
            .map_err(|e| EstateError::SubstrateUnavailable(e.to_string()))?;

        // Validate bitmap layout version compatibility per spec §13.2:
        // bitmap bit positions are part of the on-disk contract, so a
        // mismatched version requires an explicit migration before this kit
        // can read the data.
        if manifest.bitmap_layout_version != EXPECTED_BITMAP_LAYOUT_VERSION {
            return Err(EstateError::ManifestMismatch {
                key: ManifestKey::BitmapLayoutVersion.as_str().to_string(),
                found: manifest.bitmap_layout_version,
                expected: EXPECTED_BITMAP_LAYOUT_VERSION.to_string(),
            });
        }
        Estate::from_manifest(store, manifest, identity_posture, frozen)
    }
}
