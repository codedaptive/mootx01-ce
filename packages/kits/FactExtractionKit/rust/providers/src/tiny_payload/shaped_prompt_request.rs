use serde::{Deserialize, Serialize};

/// `shapedPrompt`: an exact shaped template and its whole work budget.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapedPromptRequest {
    pub prompt: String,
    pub maximum_input_tokens: usize,
    /// The work budget's chunk and fact bounds, carried as Swift's shaped
    /// prompt carries them.
    pub maximum_chunks: usize,
    pub maximum_facts: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline_unix_milliseconds: Option<i64>,
}
