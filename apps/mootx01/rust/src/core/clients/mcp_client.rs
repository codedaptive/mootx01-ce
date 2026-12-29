//! `McpClient`, one entry of the MCP client registry; its impl blocks live in
//! `core/clients/mcp_client/`.

use super::ConfigFormat;

mod config_path;
mod detected;
mod windows_claude_msix_package;
mod wired;

#[derive(Debug, Clone)]
pub struct McpClient {
    pub id: &'static str,
    pub display_name: &'static str,
    /// Home-relative config path for this platform; None when the client
    /// does not exist on this platform (e.g. Claude Desktop on Linux).
    pub(super) config_rel: Option<&'static str>,
    pub format: ConfigFormat,
    /// Client accepts a native HTTP entry pointing at the resident daemon.
    pub supports_local_http: bool,
    /// HTTP entry shape: true → {"type":"http","url":…}; false → {"url":…}.
    pub http_entry_includes_type: bool,
    /// Client requires a stdio command entry; the proxy subcommand bridges
    /// frames to the resident daemon (Claude Desktop).
    pub use_proxy_bridge: bool,
}
