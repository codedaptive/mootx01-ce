// scoped_model_id.rs: `ScopedModelID`, a model identity under a provider scope.

use super::{ProviderScope, ProviderScopeKind};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ScopedModelID {
    pub model: String,
    pub scope: ProviderScope,
}

impl ScopedModelID {
    pub fn new(model: impl Into<String>, scope: ProviderScope) -> Self { Self { model: model.into(), scope } }
    pub fn raw_value(&self) -> String {
        match &self.scope {
            ProviderScope::Estate => self.model.clone(),
            ProviderScope::Wing { node_id } | ProviderScope::Room { node_id } => format!("{}/{node_id}",self.model),
        }
    }
    pub fn parse(raw_value: &str, expected_scope: ProviderScopeKind) -> Result<Self, String> {
        let pieces: Vec<_> = raw_value.split('/').collect();
        if pieces.is_empty() || pieces[0].is_empty() { return Err(format!("invalid scoped model identity: {raw_value}")); }
        let scope = match expected_scope {
            ProviderScopeKind::Estate if pieces.len() == 1 => ProviderScope::Estate,
            ProviderScopeKind::Wing if pieces.len() == 2 && uuid::Uuid::parse_str(pieces[1]).is_ok() =>
                ProviderScope::Wing { node_id: pieces[1].into() },
            ProviderScopeKind::Room if pieces.len() == 2 && uuid::Uuid::parse_str(pieces[1]).is_ok() =>
                ProviderScope::Room { node_id: pieces[1].into() },
            _ => return Err(format!("invalid scoped model identity: {raw_value}")),
        };
        Ok(Self { model: pieces[0].into(), scope })
    }
}
