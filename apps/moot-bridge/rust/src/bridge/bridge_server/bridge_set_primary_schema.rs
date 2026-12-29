use crate::bridge::{BridgeServer, SET_PRIMARY_TOOL};
use serde_json::{json, Value};

impl BridgeServer {
    pub fn bridge_set_primary_schema() -> Value {
        json!({
            "name": SET_PRIMARY_TOOL,
            "description": "Switch which memory backend is PRIMARY (serves reads and returns its \
                response to you). Writes always fan out to BOTH backends regardless. Effective \
                immediately, mid-session.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "backend": { "type": "string", "description": "The name of the backend to make primary." }
                },
                "required": ["backend"]
            }
        })
    }
}
