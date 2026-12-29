//! core/mcp_ownership.rs — index of plugin-owned MCP connections: MCP connection
//! ownership and install-moment dedupe; the pieces live in `core/mcp_ownership/`. The two
//! ports are kept in sync by hand.
//!
//! The CLI installer and a client's plugin can both supply an MCP connection.
//! Claude Code and Codex each use `mootx01@mootx01`, with distinct installation
//! and enablement files. Only an installed, enabled plugin owns the connection;
//! the installer then skips competing direct wiring. Install-time JSON dedupe
//! removes only `OursDefault` entries (§4); Codex registration handles TOML
//! cleanup. A data-dir/estate override is `Foreign` and never auto-removed;
//! callers report it by name and path instead.

mod classify;
mod codex_installed_version;
mod compare_version_components;
mod installed_entry;
mod installed_version;
mod is_codex_plugin_enabled;
mod is_plugin_enabled;
mod is_plugin_installed;
mod mcp_entry_ownership;
mod owns_codex_connection;
mod owns_connection;
mod owns_connection_for_client;
mod plugin_owned_clients;
mod recorded_plugin_disable;
#[cfg(test)]
mod test_support;
mod version_skew_advisory;
mod write_plugin_enabled;

pub use classify::classify;
pub use codex_installed_version::codex_installed_version;
pub(crate) use installed_entry::installed_entry;
pub use installed_version::installed_version;
pub use is_codex_plugin_enabled::is_codex_plugin_enabled;
pub use is_plugin_enabled::is_plugin_enabled;
pub use is_plugin_installed::is_plugin_installed;
pub use mcp_entry_ownership::McpEntryOwnership;
pub use owns_codex_connection::owns_codex_connection;
pub use owns_connection::owns_connection;
pub use owns_connection_for_client::owns_connection_for_client;
pub use plugin_owned_clients::plugin_owned_clients;
pub use recorded_plugin_disable::recorded_plugin_disable;
pub use version_skew_advisory::version_skew_advisory;
pub use write_plugin_enabled::write_plugin_enabled;
