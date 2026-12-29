//! `owns_connection`: whether the Claude Code plugin owns the MCP connection.

use std::path::Path;

use super::{is_plugin_enabled, is_plugin_installed};

/// True when the plugin both HAS an installed entry and IS enabled — the
/// combined condition that actually means "this plugin owns the MCP
/// connection right now. Callers
/// deciding whether to skip/remove a direct entry must use this, not
/// `is_plugin_installed` alone.
pub fn owns_connection(plugin_id: &str, home: &Path) -> bool {
    is_plugin_installed(plugin_id, home) && is_plugin_enabled(plugin_id, home)
}

#[cfg(test)]
#[path = "owns_connection_tests.rs"]
mod tests;
