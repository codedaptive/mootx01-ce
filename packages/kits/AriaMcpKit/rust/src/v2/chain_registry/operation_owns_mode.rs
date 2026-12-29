//! Whether an operation declares `mode` in its own v2 input schema; shared by
//! the pre-decode mode stripping and the global mode declaration read.

pub(super) fn operation_owns_mode(tool_name: &str) -> bool {
    crate::v2::catalog::selected_registry()
        .operation(tool_name)
        .and_then(|operation| operation.input_schema.get("properties"))
        .and_then(|properties| properties.as_object())
        .map(|properties| properties.contains_key("mode"))
        .unwrap_or(false)
}
