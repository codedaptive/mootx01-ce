use serde::{Deserialize, Serialize};
use super::ClassifierScore;

/// A `classify` answer: the backend's classification without its request id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassifierOutput {
    pub scores: Vec<ClassifierScore>,
    pub covered_labels: usize,
    pub truncated: bool,
}
