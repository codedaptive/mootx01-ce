// ComposedMemberBody: one returned member body.

use serde::{Deserialize, Serialize};

/// One returned member body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ComposedMemberBody {
    /// The drawer's storage id.
    pub id: String,
    /// The drawer's verbatim content.
    pub content: String,
}
