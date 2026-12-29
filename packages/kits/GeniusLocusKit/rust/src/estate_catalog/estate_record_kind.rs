// EstateRecordKind: registered in the catalog file, or transient.

use serde::Deserialize;
use serde::Serialize;

/// Whether a record is stored in `estatecatalog.json` or exists for one invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EstateRecordKind {
    Registered,
    Transient,
}
