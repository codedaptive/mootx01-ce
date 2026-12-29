use serde::{Deserialize, Serialize};
use super::ClassifierLabel;

/// `classify`: one classification for a loaded package. The runtime's request
/// id stays in the parent; the deadline crosses as Unix milliseconds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassifierRequest {
    pub package_id: String,
    pub text: String,
    pub labels: Vec<ClassifierLabel>,
    pub multi_label: bool,
    pub task_recipe: String,
    pub limit: usize,
    pub deadline_unix_milliseconds: i64,
}
