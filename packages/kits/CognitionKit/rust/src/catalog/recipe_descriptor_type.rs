use crate::capability::NeuronKitCapability;
use serde::{Deserialize, Serialize};

/// Metadata for one recipe. The `serde` field names fix the wire shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeDescriptor {
    pub name: String,
    pub version: String,
    pub description: String,
    #[serde(rename = "requiredCapabilities")]
    pub required_capabilities: Vec<NeuronKitCapability>,
}
