//! core/clients.rs — index of the MCP client registry (spec §4.2's 12-agent table);
//! the pieces live in `core/clients/`.
//!
//! `config_path` is home-relative except where a platform demands otherwise
//! (Claude Desktop, Cline live under the platform's app-config base).
//!
//! Platform notes (spec §8 item 3 — Windows/Linux paths verified per client
//! as install lands; the dotfile CLIs document identical home-relative paths
//! on every OS):
//!   Claude Desktop — macOS `Library/Application Support/Claude/…`,
//!     Windows `%APPDATA%\Claude\…`; no Linux build.
//!   Cline — VS Code globalStorage: macOS `Library/Application Support/Code/…`,
//!     Linux `.config/Code/…`, Windows `%APPDATA%\Code\…`.

mod config_format;
mod join_rel;
mod mcp_client;
mod server_names;
mod supported;
#[cfg(test)]
mod test_support;

pub use config_format::ConfigFormat;
pub(crate) use join_rel::join_rel;
pub use mcp_client::McpClient;
pub use server_names::{PLUGIN_SERVER_NAME, SERVER_NAME};
pub use supported::supported;
