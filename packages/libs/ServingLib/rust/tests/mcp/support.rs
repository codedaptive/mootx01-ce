use std::cell::RefCell;
use std::collections::BTreeMap;

use serving_lib::{to_sj, wire_json_to_string, JSONRPCError, JsonValue, McpToolHost};

pub fn jv(value: serde_json::Value) -> JsonValue {
    JsonValue::try_from(value).unwrap()
}

pub fn wire(value: JsonValue) -> String {
    wire_json_to_string(&to_sj(value))
}

pub struct StandInHost {
    pub extra_server_info: BTreeMap<String, JsonValue>,
    pub extra_capabilities: BTreeMap<String, JsonValue>,
    pub tools: Vec<JsonValue>,
    pub calls: RefCell<Vec<(String, JsonValue, BTreeMap<String, JsonValue>)>>,
}

impl StandInHost {
    pub fn plain() -> Self {
        StandInHost {
            extra_server_info: BTreeMap::new(),
            extra_capabilities: BTreeMap::new(),
            tools: Vec::new(),
            calls: RefCell::new(Vec::new()),
        }
    }
}

impl McpToolHost for StandInHost {
    fn server_name(&self) -> &str {
        "srv"
    }

    fn server_version(&self) -> &str {
        "1.2.3"
    }

    fn extra_server_info(&self) -> BTreeMap<String, JsonValue> {
        self.extra_server_info.clone()
    }

    fn extra_capabilities(&self) -> BTreeMap<String, JsonValue> {
        self.extra_capabilities.clone()
    }

    fn tools(&self) -> Vec<JsonValue> {
        self.tools.clone()
    }

    fn call(&self, name: &str, arguments: JsonValue, params: &BTreeMap<String, JsonValue>) -> Result<JsonValue, JSONRPCError> {
        self.calls.borrow_mut().push((name.to_owned(), arguments, params.clone()));
        Ok(JsonValue::String("done".to_owned()))
    }
}
