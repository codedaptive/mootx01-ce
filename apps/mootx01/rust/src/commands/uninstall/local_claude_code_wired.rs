use std::path::Path;

use crate::core::clients::SERVER_NAME;
use crate::core::merge;

pub(super) fn local_claude_code_wired(project_dir: &Path) -> bool {
    let Ok(bytes) = std::fs::read(project_dir.join(".mcp.json")) else {
        return false;
    };
    let lossy = String::from_utf8_lossy(&bytes);
    let Ok(v) = serde_json::from_str::<serde_json::Value>(merge::strip_bom(&lossy)) else {
        return false;
    };
    v.get("mcpServers")
        .and_then(|s| s.get(SERVER_NAME))
        .is_some()
}
