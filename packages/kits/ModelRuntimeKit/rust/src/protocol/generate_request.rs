use serde::{Deserialize, Serialize};

/// `generate`: one structured generation for a loaded package (LLMLingua's
/// token scores). The runtime's request id stays in the parent; the rendered
/// input crosses as UTF-8 text (every producer renders JSON), the deadline as
/// Unix milliseconds. Swift twin: `GenerateRequest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateRequest {
    pub package_id: String,
    pub rendered_input: String,
    pub maximum_output_tokens: usize,
    pub deadline_unix_milliseconds: i64,
}
