use crate::v2::registry::V2EffectiveRegistry;

use super::selected_registry_with_vault;

pub fn selected_registry() -> V2EffectiveRegistry {
    selected_registry_with_vault(crate::tool_list::vault_enabled())
}
