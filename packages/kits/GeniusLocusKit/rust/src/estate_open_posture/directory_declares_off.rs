// EstateOpenPosture::directory_declares_off: the off test beside a given declaration.

use std::path::Path;

use crate::estate_catalog::EstateManifestEncryption;
use super::EstateOpenPosture;

impl EstateOpenPosture {
    /// Whether the `estate.json` beside `database` declares encryption off: the
    /// off test for a file form given a declaration.
    ///
    /// A refused read is not off, because the caller supplied the declaration:
    /// a renamed record's caller passes the record's own, and the read here
    /// refuses that manifest under the directory's name. A file form given no
    /// declaration uses `directory_manifest_encryption`, which reports the refusal.
    pub(super) fn directory_declares_off(database: &Path) -> bool {
        matches!(Self::directory_manifest_encryption(database), Ok(Some(EstateManifestEncryption::Off)))
    }
}
