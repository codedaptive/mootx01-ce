use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CognitionRecipeDescriptor {
    pub name: String,
    pub version: String,
    pub description: String,
    /// The NeuronKit capabilities this recipe requires. Present in verbose
    /// mode only; omitted in terse mode to keep the listing compact.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_capabilities: Option<Vec<String>>,
}
