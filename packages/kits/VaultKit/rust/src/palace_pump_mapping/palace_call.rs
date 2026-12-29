use std::collections::BTreeMap;

/// The MemPalace call a [`PalaceItem`](crate::palace_item::PalaceItem) maps to: the tool name and its native
/// argument map (the envelope is already folded into the noun's text arg).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PalaceCall {
    /// The MemPalace MCP tool name.
    pub tool: String,
    /// The native arguments, keyed by the MemPalace arg name.
    pub arguments: BTreeMap<String, serde_json::Value>,
}
