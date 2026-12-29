// CatalogFile: the on-file shape of `estatecatalog.json`.

use serde::Deserialize;
use serde::Serialize;

use super::CatalogEntry;

/// `estatecatalog.json`. Every path is absolute: the default database location
/// and each estate directory. The configuration directory is never recorded
/// in the file; it is where the file is. An entry's `backend` is optional
/// and absent for SQLite, so a file written before the field existed reads
/// as every estate on SQLite. `mounted` names the registered estates mounted
/// beside the default, in mount order; it is left out of the file when empty,
/// so a catalog with no mounts keeps the exact bytes it had before the field
/// existed, and a file without it reads as the default mounted alone.
///
/// Field order is the serialised key order. It must stay alphabetical, the
/// order the Swift writer's sorted keys produce, so both ports write the same
/// file: `mounted` sits between `estates` and `version`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CatalogFile {
    #[serde(rename = "defaultLocation")]
    pub(crate) default_location: String,
    pub(crate) estates: Vec<CatalogEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) mounted: Option<Vec<String>>,
    pub(crate) version: u32,
}

impl CatalogFile {
    pub(crate) const CURRENT_VERSION: u32 = 1;
}
