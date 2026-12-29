// provider_scope.rs: `ProviderScope`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProviderScope {
    Estate,
    Wing { #[serde(rename = "nodeId")] node_id: String },
    Room { #[serde(rename = "nodeId")] node_id: String },
}
