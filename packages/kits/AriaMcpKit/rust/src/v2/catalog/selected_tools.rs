use serde_json::Value;

use super::{selected_registry, selected_tools_for_registry};

pub fn selected_tools() -> Value {
    selected_tools_for_registry(&selected_registry())
}
