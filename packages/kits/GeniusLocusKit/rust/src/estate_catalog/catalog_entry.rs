// CatalogEntry: one estate entry of `estatecatalog.json`.

use serde::Deserialize;
use serde::Serialize;

use super::EstateBackend;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct CatalogEntry {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) backend: Option<EstateBackend>,
    pub(crate) name: String,
    pub(crate) path: String,
}
