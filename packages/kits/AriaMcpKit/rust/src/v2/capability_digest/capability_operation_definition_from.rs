use crate::v2::operation::{V2OperationDescriptor, V2OperationEffect};

use super::{CapabilityEffect, CapabilityOperationDefinition};

impl From<&V2OperationDescriptor> for CapabilityOperationDefinition {
    fn from(descriptor: &V2OperationDescriptor) -> Self {
        let effect = match descriptor.effect {
            V2OperationEffect::Read => CapabilityEffect::Read,
            V2OperationEffect::Write => CapabilityEffect::Write,
        };
        Self {
            identity: descriptor.identity.clone(),
            name: descriptor.public_name.clone(),
            effect,
            availability: true,
            input_schema: descriptor.input_schema.clone(),
            output_schema: descriptor.projection.output_schema.clone(),
            help: Some(serde_json::json!({
                "description": descriptor.help.description,
                "example": descriptor.help.example,
                "intents": descriptor.help.intents,
            })),
            recipe_bindings: descriptor.recipe_bindings.clone(),
        }
    }
}
