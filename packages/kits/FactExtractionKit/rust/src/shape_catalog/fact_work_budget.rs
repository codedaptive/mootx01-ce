use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactWorkBudget {
    pub maximum_input_tokens: usize,
    pub maximum_chunks: usize,
    pub maximum_facts: usize,
    pub deadline_unix_milliseconds: Option<i64>,
}
