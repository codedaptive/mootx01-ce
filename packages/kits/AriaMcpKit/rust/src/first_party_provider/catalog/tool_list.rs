use serde_json::{json, Value};

use super::DESCRIPTORS;

pub(crate) fn tool_list() -> Vec<Value> {
    let mut descriptors: Vec<_> = DESCRIPTORS.iter().collect();
    descriptors.sort_by(|left, right| left.public_name.cmp(&right.public_name));
    descriptors
        .into_iter()
        .map(|descriptor| json!({
            "name": descriptor.public_name,
            "description": descriptor.help.description,
            "inputSchema": descriptor.input_schema,
            "outputSchema": descriptor.projection.output_schema,
            "annotations": descriptor.annotations.hints(),
        }))
        .collect()
}
