use serde::{Deserialize, Serialize};

/// A `generate` answer: the backend's generation, its bytes as UTF-8 text (a
/// child refuses output that is not UTF-8 as `malformedOutput`). An absent
/// token count is omitted. Swift twin: `GenerationOutput`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationOutput {
    pub text: String,
    pub stop_reason: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<usize>,
}
