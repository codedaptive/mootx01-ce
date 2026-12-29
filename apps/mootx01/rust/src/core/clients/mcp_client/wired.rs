//! `McpClient::wired`: whether a client's config carries the mootx01 entry.

use std::path::Path;

use super::McpClient;
use crate::core::clients::{ConfigFormat, SERVER_NAME};

impl McpClient {
    /// Whether this client's config currently carries the mootx01 entry.
    /// Format-aware: JSON looks for `<servers_key>.mootx01` (matching the
    /// Swift installer's merge key), TOML for the `[mcp_servers.mootx01]`
    /// table, YAML for file existence (Continue per-server file) or a
    /// two-space-indented `mootx01:` entry line (Hermes shared YAML).
    pub fn wired(&self, home: &Path) -> bool {
        let Some(path) = self.config_path(home) else {
            return false;
        };
        match self.format {
            ConfigFormat::Json => {
                let Ok(bytes) = std::fs::read(&path) else { return false };
                // Strip a possible leading UTF-8 BOM before parsing — a BOM'd
                // config (Windows PowerShell 5.1 writes one) would otherwise
                // read as "not wired" and trigger a redundant re-wire.
                let lossy = String::from_utf8_lossy(&bytes);
                let Ok(v) =
                    serde_json::from_str::<serde_json::Value>(crate::core::merge::strip_bom(&lossy))
                else {
                    return false;
                };
                v.get(self.json_servers_key())
                    .and_then(|s| s.get(SERVER_NAME))
                    .is_some()
            }
            ConfigFormat::Toml => {
                let Ok(text) = std::fs::read_to_string(&path) else { return false };
                let header = format!("[mcp_servers.{SERVER_NAME}]");
                text.lines().any(|l| l.trim() == header)
            }
            ConfigFormat::Yaml => {
                // Continue's per-server file (mootx01.yaml) existing means
                // wired; a shared YAML (Hermes config.yaml) must mention the
                // server name.
                if path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|n| n.starts_with(SERVER_NAME))
                    .unwrap_or(false)
                {
                    path.exists()
                } else {
                    // Shared YAML (Hermes): wired = our entry line exists
                    // under 2-space indent (a comment mentioning the name
                    // must not count).
                    std::fs::read_to_string(&path)
                        .map(|t| {
                            t.lines()
                                .any(|l| l.trim_end() == format!("  {SERVER_NAME}:"))
                        })
                        .unwrap_or(false)
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "wired_tests.rs"]
mod tests;
