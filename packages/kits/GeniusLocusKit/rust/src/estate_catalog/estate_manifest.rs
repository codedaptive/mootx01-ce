// EstateManifest: the estate's own manifest, `estate.json`.

use serde::Deserialize;
use serde::Serialize;

use crate::estate_format::EstateFormatVersion;
use super::EstateManifestEncryption;

/// The estate's own manifest, stored as `estate.json` in its directory.
/// Written when the estate is created and whenever a recorded fact changes;
/// read by anything that needs to know about the estate without opening it.
///
/// Fields are declared alphabetically, so serde writes the keys in sorted order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EstateManifest {
    /// ISO8601, UTC. Passed in; the catalog never reads the clock.
    pub created: String,
    pub encryption: EstateManifestEncryption,
    /// The `estate.json` file format version.
    #[serde(rename = "fileVersion")]
    pub file_version: u32,
    /// The estate format the estate was last written at.
    #[serde(rename = "formatVersion")]
    pub format_version: EstateFormatVersion,
    /// The estate's name; the same word as its directory.
    pub name: String,
    /// The composite schema version the estate was last written at.
    #[serde(rename = "schemaVersion")]
    pub schema_version: u32,
}

impl EstateManifest {
    /// The `estate.json` file format version this code writes and accepts.
    pub const CURRENT_FILE_VERSION: u32 = 1;

    /// The only keys `estate.json` may carry. A manifest with any other key
    /// is refused: a path, a redirect or any field this version does not know
    /// could hide a rogue database under a manifest that looks right.
    pub const ALLOWED_KEYS: [&'static str; 6] =
        ["fileVersion", "name", "schemaVersion", "formatVersion", "encryption", "created"];

    pub fn new(
        name: impl Into<String>,
        schema_version: u32,
        format_version: EstateFormatVersion,
        encryption: EstateManifestEncryption,
        created: impl Into<String>,
    ) -> Self {
        EstateManifest {
            created: created.into(),
            encryption,
            file_version: Self::CURRENT_FILE_VERSION,
            format_version,
            name: name.into(),
            schema_version,
        }
    }
}
