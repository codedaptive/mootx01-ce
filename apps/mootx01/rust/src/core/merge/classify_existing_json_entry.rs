//! The ownership of an existing JSON entry, shared by the ownership-aware removals.

use std::path::Path;

use super::strip_bom::strip_bom;

/// Read-only classification + conditional removal of a JSON
/// `<servers_key>.<server_name>` entry. Parse failures are
/// treated the same as "absent" (`NotPresent`) — mirrors Swift's
/// `try?`-based forgiving decode, since a malformed config is not something
/// this installer wrote and should not surface as a hard error from a
/// dedupe/uninstall pass.
pub(super) fn classify_existing_json_entry(
    path: &Path,
    servers_key: &str,
    server_name: &str,
) -> Option<crate::core::mcp_ownership::McpEntryOwnership> {
    if !path.exists() {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let lossy = String::from_utf8_lossy(&bytes);
    let text = strip_bom(&lossy);
    let root: serde_json::Value = serde_json::from_str(text).ok()?;
    let entry = root.get(servers_key)?.get(server_name)?;
    Some(crate::core::mcp_ownership::classify(entry))
}
