use crate::bridge::{BridgeServer, STATUS_TOOL};
use serde_json::{json, Value};

impl BridgeServer {
    pub fn bridge_status_schema() -> Value {
        json!({
            "name": STATUS_TOOL,
            "description": "Report the current primary backend, a latency summary per series, \
                and the total count of secondary write failures.",
            "inputSchema": { "type": "object", "properties": {} }
        })
    }
}
