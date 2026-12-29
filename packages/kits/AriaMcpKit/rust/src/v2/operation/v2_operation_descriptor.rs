use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{V2Availability, V2HelpMetadata, V2OperationEffect, V2ResultProjection, V2ToolAnnotations};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct V2OperationDescriptor {
    pub identity: String,
    pub public_name: String,
    pub effect: V2OperationEffect,
    pub availability: V2Availability,
    pub input_schema: Value,
    pub projection: V2ResultProjection,
    pub help: V2HelpMetadata,
    pub lens_lane_member: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recipe_bindings: Vec<String>,
    #[serde(skip)]
    pub annotations: V2ToolAnnotations,
}
