use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactSourceSpan {
    pub start: usize,
    pub end: usize,
    pub start_utf8_byte: usize,
    pub end_utf8_byte: usize,
}
