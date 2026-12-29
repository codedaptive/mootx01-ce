use std::collections::BTreeMap;

use crate::frames::{JSONRPCError, JsonValue};

pub trait McpToolHost {
    fn server_name(&self) -> &str;

    fn server_version(&self) -> &str;

    fn extra_server_info(&self) -> BTreeMap<String, JsonValue> {
        BTreeMap::new()
    }

    fn extra_capabilities(&self) -> BTreeMap<String, JsonValue> {
        BTreeMap::new()
    }

    fn tools(&self) -> Vec<JsonValue>;

    fn call(&self, name: &str, arguments: JsonValue, params: &BTreeMap<String, JsonValue>) -> Result<JsonValue, JSONRPCError>;
}
