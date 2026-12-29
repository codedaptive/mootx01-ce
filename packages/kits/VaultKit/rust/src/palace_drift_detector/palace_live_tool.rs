use std::collections::BTreeSet;

use super::PalaceDriftError;

/// The live shape of one tool from `tools/list`: its name and its
/// `inputSchema.required` set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalaceLiveTool {
    /// The live MCP tool name.
    pub name: String,
    /// The live `inputSchema.required` argument names.
    pub required_args: BTreeSet<String>,
}

impl PalaceLiveTool {
    /// Parse the live tools from a `tools/list` result JSON. Accepts either the
    /// bare result object (`{ "tools": [...] }`) or a JSON-RPC envelope
    /// (`{ "result": { "tools": [...] } }`). Tolerant of extra keys.
    pub fn parse(tools_list_json: &[u8]) -> Result<Vec<PalaceLiveTool>, PalaceDriftError> {
        let root: serde_json::Value =
            serde_json::from_slice(tools_list_json).map_err(|_| PalaceDriftError::UnreadableToolsList)?;
        let tools = root
            .get("tools")
            .or_else(|| root.get("result").and_then(|r| r.get("tools")))
            .and_then(|t| t.as_array())
            .ok_or(PalaceDriftError::UnreadableToolsList)?;
        let mut out = Vec::new();
        for entry in tools {
            let name = match entry.get("name").and_then(|v| v.as_str()) {
                Some(n) => n.to_owned(),
                None => continue,
            };
            let required = entry
                .get("inputSchema")
                .and_then(|s| s.get("required"))
                .and_then(|r| r.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_owned()))
                        .collect::<BTreeSet<String>>()
                })
                .unwrap_or_default();
            out.push(PalaceLiveTool {
                name,
                required_args: required,
            });
        }
        Ok(out)
    }
}
