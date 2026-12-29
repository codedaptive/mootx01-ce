use serde::{Deserialize, Serialize};

/// `classifierUnload`: drop one package from the classifier worker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassifierUnload {
    pub package_id: String,
}
