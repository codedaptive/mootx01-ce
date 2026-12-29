//! `owns_codex_connection`: whether the Codex plugin owns the MCP connection.

use std::path::Path;

use super::{codex_installed_version, is_codex_plugin_enabled};

/// True only when the Codex plugin is enabled and has a readable cached version.
pub fn owns_codex_connection(plugin_id: &str, home: &Path) -> bool {
    is_codex_plugin_enabled(plugin_id, home) && codex_installed_version(plugin_id, home).is_some()
}
