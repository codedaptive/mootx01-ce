use serde_json::{json, Value};
use crate::community_handler::{CommunityToolHandler, FirstPartyRecallPolicy};
use serving_lib::JSONRPCError;

pub(super) struct ListHandler(pub(super) Vec<Value>);

impl CommunityToolHandler for ListHandler {
    fn is_community_tool(&self, name: &str) -> bool { name == "moot_community_probe" }
    fn community_tool_list(&self) -> Vec<Value> { self.0.clone() }
    fn dispatch(&self, _: &str, _: &Value, _: FirstPartyRecallPolicy) -> Result<Value, JSONRPCError> {
        Ok(json!({}))
    }
}

pub(super) fn nested_130_levels() -> Value {
    nested_130_levels_around(json!(null))
}

pub(super) fn nested_130_levels_around(leaf: Value) -> Value {
    (0..130).fold(leaf, |inner, _| json!([inner]))
}

pub(super) fn nested_object_130_levels() -> Value {
    (0..130).fold(json!(null), |inner, _| json!({"a": inner}))
}

pub(super) struct DeepCallHandler;

impl CommunityToolHandler for DeepCallHandler {
    fn is_community_tool(&self, name: &str) -> bool { name == "moot_community_probe" }
    fn community_tool_list(&self) -> Vec<Value> { Vec::new() }
    fn dispatch(&self, _: &str, _: &Value, _: FirstPartyRecallPolicy) -> Result<Value, JSONRPCError> {
        Ok(nested_130_levels())
    }
}
