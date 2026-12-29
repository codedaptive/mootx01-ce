//! `McpClient::config_path` and `json_servers_key`: where a client's config lives and its servers key.

use std::path::{Path, PathBuf};

#[cfg(target_os = "windows")]
use super::windows_claude_msix_package::windows_claude_msix_package;
#[cfg(target_os = "windows")]
use crate::core::local_app_data::local_app_data;
use super::McpClient;
use crate::core::clients::join_rel;

impl McpClient {
    /// Absolute config path for this platform, or None when the client does
    /// not exist here. On Windows, AppData-rooted clients honor a relocated
    /// `%APPDATA%`/`%LOCALAPPDATA%` rather than assuming home-relative
    /// defaults (verified live on Windows 11 ARM64). Hermes resolves
    /// `HERMES_HOME` → `%LOCALAPPDATA%\hermes` (Windows) → `~/.hermes`
    /// (POSIX), per hermes_constants._get_platform_default_hermes_home.
    pub fn config_path(&self, home: &Path) -> Option<PathBuf> {
        if self.id == "hermes" {
            if let Some(hh) = std::env::var("HERMES_HOME")
                .ok()
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
            {
                return Some(PathBuf::from(hh).join("config.yaml"));
            }
            #[cfg(target_os = "windows")]
            {
                return Some(local_app_data(home).join("hermes").join("config.yaml"));
            }
        }
        #[cfg(target_os = "windows")]
        {
            // Claude Desktop is MSIX-aware (Store vs Win32 config locations).
            if self.id == "claude-desktop" {
                return Some(windows_claude_desktop_config(home));
            }
            if self.id == "cline" {
                if let Some(appdata) = std::env::var("APPDATA")
                    .ok()
                    .filter(|v| !v.is_empty())
                    .map(PathBuf::from)
                {
                    // join_rel splits on '/' so each component is appended with the
                    // OS-native separator — all-backslash on Windows.
                    return Some(join_rel(
                        &appdata,
                        "Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json",
                    ));
                }
            }
        }
        if self.id == "opencode" {
            // opencode reads opencode.json OR opencode.jsonc; prefer the one
            // that exists (verified live: a real install with only the .jsonc
            // must not gain a second config file). Note: a .jsonc carrying
            // comments will fail our strict-JSON parse and be refused — the
            // honest outcome until a comment-preserving merge exists.
            let jsonc = home.join(".config/opencode/opencode.jsonc");
            if jsonc.exists() {
                return Some(jsonc);
            }
        }
        // Use join_rel (segment-by-segment join) so the resolved path uses the
        // OS-native separator on every platform. A bare home.join(".codex/config.toml")
        // keeps the `/` in the relative part and produces mixed separators on Windows
        // (e.g. C:\Users\Bob/.codex/config.toml); join_rel produces all-backslash there.
        self.config_rel.map(|r| join_rel(home, r))
    }

    /// JSON servers key for this client. opencode's schema
    /// (https://opencode.ai/config.json) puts servers under top-level `mcp`;
    /// every other JSON client uses `mcpServers`.
    pub fn json_servers_key(&self) -> &'static str {
        if self.id == "opencode" {
            "mcp"
        } else {
            "mcpServers"
        }
    }
}

/// Resolve the Claude Desktop `claude_desktop_config.json` path on Windows,
/// preferring the MSIX/Store package's virtualized Roaming location when that
/// package is installed, else the Win32 `%APPDATA%\Claude` location. Both
/// distributions read their config from the returned file.
#[cfg(target_os = "windows")]
fn windows_claude_desktop_config(home: &Path) -> PathBuf {
    let localappdata = local_app_data(home);
    if let Some(pkg) = windows_claude_msix_package(&localappdata) {
        return pkg
            .join("LocalCache")
            .join("Roaming")
            .join("Claude")
            .join("claude_desktop_config.json");
    }
    let appdata = std::env::var("APPDATA")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join("AppData").join("Roaming"));
    appdata.join("Claude").join("claude_desktop_config.json")
}

#[cfg(test)]
#[path = "config_path_tests.rs"]
mod tests;
