use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactSourceRevision {
    pub estate_id: String,
    pub source_id: String,
    pub content_digest: String,
    pub context_revision: String,
}
