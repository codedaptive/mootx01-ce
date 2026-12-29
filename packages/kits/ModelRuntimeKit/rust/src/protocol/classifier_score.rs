use serde::{Deserialize, Serialize};

/// One score of a `classification` answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassifierScore {
    pub label_id: String,
    pub value: f64,
}
