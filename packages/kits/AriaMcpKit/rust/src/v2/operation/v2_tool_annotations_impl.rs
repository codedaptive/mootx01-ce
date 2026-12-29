use serde_json::{json, Value};

use super::V2ToolAnnotations;

impl V2ToolAnnotations {
    pub fn hints(&self) -> Value {
        json!({
            "readOnlyHint": self.read_only,
            "destructiveHint": self.destructive,
            "openWorldHint": self.open_world,
        })
    }
}
