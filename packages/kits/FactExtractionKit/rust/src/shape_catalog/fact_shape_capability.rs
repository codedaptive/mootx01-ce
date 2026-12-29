use serde::{Deserialize, Serialize};

use crate::FactAssertionKind;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactShapeCapability {
    pub shape_ids: Vec<String>,
    pub languages: Vec<String>,
    pub text_only: bool,
    pub maximum_input_tokens: usize,
    pub supported_assertion_kinds: Vec<FactAssertionKind>,
    pub template_adapter_id: String,
}
