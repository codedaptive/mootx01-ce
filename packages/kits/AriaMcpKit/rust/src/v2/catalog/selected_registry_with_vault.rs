use crate::v2::operation::V2AvailabilityInputs;
use crate::v2::registry::{V2CatalogInput, V2EffectiveRegistry};

use super::mcp_descriptors::mcp_descriptors;

pub fn selected_registry_with_vault(vault_on: bool) -> V2EffectiveRegistry {
    let mut inputs = V2AvailabilityInputs::new("aria-v2");
    inputs.enabled_features.insert("core".to_owned());
    if vault_on {
        inputs.enabled_features.insert("vault".to_owned());
    }
    V2EffectiveRegistry::build(
        V2CatalogInput { operations: mcp_descriptors().to_vec(), directory_records: Vec::new() },
        inputs,
    )
    .expect("the generated mcp catalog must build a valid registry")
}
