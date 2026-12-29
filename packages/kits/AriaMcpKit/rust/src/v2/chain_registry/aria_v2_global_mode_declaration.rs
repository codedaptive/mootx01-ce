use std::collections::BTreeMap;

use serving_lib::JsonValue;
use crate::mode_registry::ModeDeclaration;

use super::operation_owns_mode::operation_owns_mode;

pub(crate) fn aria_v2_global_mode_declaration(
    tool_name: &str,
    arguments: &BTreeMap<String, JsonValue>,
) -> Option<ModeDeclaration> {
    if operation_owns_mode(tool_name) {
        return None;
    }
    arguments
        .get("mode")
        .and_then(JsonValue::as_str)
        .map(ModeDeclaration::parse)
}
