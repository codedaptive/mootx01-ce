use serde::{Deserialize, Serialize};

use super::{V2Availability, V2HelpMetadata};

/// A help-directory record that is intentionally absent from `tools/list`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct V2DirectoryRecord {
    pub recipe_id: String,
    pub callable_tools: Vec<String>,
    pub availability: V2Availability,
    pub help: V2HelpMetadata,
}
