// EstateOpenPosture: the declaration in the `estate.json` beside a database file.

use std::path::Path;

use crate::estate_catalog::EstateManifestEncryption;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;

impl EstateOpenPosture {
    /// The declaration in the `estate.json` beside `database`, read through the
    /// catalog's gate: `None` when there is no manifest, `ManifestRefused` when
    /// the catalog refuses it or the files beside it.
    pub(super) fn directory_manifest_encryption(database: &Path) -> Result<Option<EstateManifestEncryption>, EstateOpenPostureError> {
        Self::manifest_encryption_of(&Self::directory_record(database))
    }
}
