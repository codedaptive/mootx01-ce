//! Explicit disposal of an estate's private identity key through LocusKit.
//!
//! Never loads or mints a key, and never disposes of the database key. A missing
//! key succeeds; store failures are logged and returned unchanged.
//!
//! The intended caller is elevated `mootx01 db delete` (R-217 item 7 / R-219
//! item 7). After its checks it reads the UUID through the kits and disposes of
//! the identity key before removing anything. It separately disposes of the
//! database key after removing the estate's files (R-216). An identity deletion
//! failure must leave the files and catalog record intact for a retry.
//!
//! `EstateCoordinator::destroy` tears down only derived recall state and vectors,
//! then closes the estate. It disposes of no key and rewrites no canonical row.

use std::path::Path;
use locus_kit::{EstateIdentityKeyStore, FileEstateIdentityKeyStore};
use locus_kit::estate_types::EstateError;
use uuid::Uuid;

use crate::EstateCoordinator;

impl EstateCoordinator {
    /// Delete the estate's private identity key and crash-left staging temps.
    /// Calls the store's delete exactly once, without loading or minting a key.
    /// A missing key succeeds; any store error is logged and returned unchanged.
    pub fn dispose_estate_identity_key(
        estate_id: Uuid,
        identity_folder: &Path,
    ) -> Result<(), EstateError> {
        let result = FileEstateIdentityKeyStore::new(identity_folder.to_path_buf())
            .delete_private_key(estate_id);
        match &result {
            Ok(()) => eprintln!("GeniusLocusKit.KeyDisposal: identity key deleted for {estate_id}"),
            Err(error) => eprintln!("GeniusLocusKit.KeyDisposal: identity key deletion failed for {estate_id}: {error}"),
        }
        result
    }
}
