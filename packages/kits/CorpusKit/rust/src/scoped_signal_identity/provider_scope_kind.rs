// provider_scope_kind.rs: `ProviderScopeKind`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderScopeKind { Estate, Wing, Room }
