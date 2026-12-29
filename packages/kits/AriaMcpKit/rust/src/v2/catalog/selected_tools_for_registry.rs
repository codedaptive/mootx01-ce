use serde_json::{json, Value};

use crate::v2::registry::V2EffectiveRegistry;

pub fn selected_tools_for_registry(registry: &V2EffectiveRegistry) -> Value {
    Value::Array(
        registry
            .operations()
            .map(|operation| {
                json!({
                    "name": operation.public_name,
                    "description": operation.help.description,
                    "inputSchema": operation.input_schema,
                    "outputSchema": operation.projection.output_schema,
                    "annotations": operation.annotations.hints(),
                })
            })
            .collect(),
    )
}
