use crate::v2::operation::{
    V2Availability, V2HelpMetadata, V2OperationDescriptor, V2ResultProjection, V2ToolAnnotations,
};

use super::CatalogOperation;

impl CatalogOperation {
    pub(crate) fn descriptor(&self, availability: V2Availability) -> V2OperationDescriptor {
        V2OperationDescriptor {
            identity: self.identity.clone(),
            public_name: self.name.clone(),
            effect: self.effect,
            availability,
            input_schema: self.input_schema.clone(),
            projection: V2ResultProjection { output_schema: self.output_schema.clone(), compact_text: true },
            help: V2HelpMetadata {
                description: self.description.clone(),
                intents: self.intents.clone(),
                example: self.example.clone(),
            },
            lens_lane_member: self.lens_lane_order.is_some(),
            recipe_bindings: Vec::new(),
            annotations: V2ToolAnnotations {
                read_only: self.read_only,
                destructive: self.destructive,
                open_world: self.open_world,
            },
        }
    }
}
