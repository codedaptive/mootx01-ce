// content_index_job_kind.rs: `ContentIndexJobKind`, the kind of a `ContentIndexJob`.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContentIndexJobKind {
    Upsert,
    Remove,
}
