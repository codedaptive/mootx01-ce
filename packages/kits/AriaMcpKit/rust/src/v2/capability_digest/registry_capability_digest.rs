use crate::v2::registry::V2EffectiveRegistry;

use super::{capability_digest, CapabilityOperationDefinition};

/// Hash the effective callable definitions selected by one registry. Runtime
/// selection inputs such as build id remain outside the material.
pub fn registry_capability_digest(registry: &V2EffectiveRegistry) -> String {
    let definitions = registry
        .operations()
        .map(CapabilityOperationDefinition::from)
        .collect::<Vec<_>>();
    capability_digest(&definitions)
}
