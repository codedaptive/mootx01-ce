//! `McpClient::detected`: whether a client appears installed on this machine.

use std::path::Path;
#[cfg(target_os = "windows")]
use std::path::PathBuf;

#[cfg(target_os = "windows")]
use super::windows_claude_msix_package::windows_claude_msix_package;
use super::McpClient;

impl McpClient {
    /// Whether this client appears to be installed on this machine.
    /// Conservative, dependency-free probes: app bundles on macOS, config
    /// dotfiles/dirs elsewhere (the dotfile CLIs create them on first run).
    pub fn detected(&self, home: &Path) -> bool {
        match self.id {
            "claude-desktop" => {
                #[cfg(target_os = "macos")]
                {
                    Path::new("/Applications/Claude.app").exists()
                }
                #[cfg(target_os = "windows")]
                {
                    // Three shapes count as "installed":
                    //  - Win32 install marker %LOCALAPPDATA%\AnthropicClaude (the
                    //    app dir).
                    //  - MSIX/Store package %LOCALAPPDATA%\Packages\Claude_* (the
                    //    Store build, whose config lives in a virtualized Roaming);
                    //  - an existing config dir (covers a configured Win32 copy).
                    // The Win32 %APPDATA%\Claude config dir often does not exist
                    // until first launch, so a config-dir-only check would miss
                    // installed-but-unconfigured copies. Wiring creates the config
                    // dir if absent (merge create_dir_all).
                    let localappdata = std::env::var("LOCALAPPDATA")
                        .ok()
                        .filter(|v| !v.trim().is_empty())
                        .map(PathBuf::from)
                        .unwrap_or_else(|| home.join("AppData").join("Local"));
                    let win32_marker = localappdata.join("AnthropicClaude").exists();
                    let msix = windows_claude_msix_package(&localappdata).is_some();
                    let config_dir_exists = self
                        .config_path(home)
                        .and_then(|p| p.parent().map(|d| d.exists()))
                        .unwrap_or(false);
                    win32_marker || msix || config_dir_exists
                }
                #[cfg(not(any(target_os = "macos", target_os = "windows")))]
                {
                    let _ = home;
                    false // no Linux build
                }
            }
            "claude-code" => home.join(".claude.json").exists() || home.join(".claude").exists(),
            "cursor" => {
                #[cfg(target_os = "macos")]
                {
                    Path::new("/Applications/Cursor.app").exists() || home.join(".cursor").exists()
                }
                #[cfg(not(target_os = "macos"))]
                {
                    home.join(".cursor").exists()
                }
            }
            "cline" => {
                // VS Code extension dir scan: ~/.vscode/extensions/saoudrizwan.claude-dev-*
                let ext = home.join(".vscode/extensions");
                std::fs::read_dir(&ext)
                    .map(|rd| {
                        rd.filter_map(|e| e.ok())
                            .filter_map(|e| e.file_name().into_string().ok())
                            .any(|n| n.starts_with("saoudrizwan.claude-dev"))
                    })
                    .unwrap_or(false)
            }
            "continue" => home.join(".continue").exists(),
            // Codex CLI and Codex Desktop share ~/.codex/config.toml, so they
            // are represented as a single entry. Detected when the shared
            // config/dir is present (all platforms) or the macOS app bundle exists.
            "codex" => {
                let config_or_dir = home.join(".codex").join("config.toml").exists()
                    || home.join(".codex").exists();
                #[cfg(target_os = "macos")]
                {
                    config_or_dir || Path::new("/Applications/Codex.app").exists()
                }
                #[cfg(not(target_os = "macos"))]
                {
                    config_or_dir
                }
            }
            "opencode" => home.join(".config/opencode").exists(),
            "hermes" => home.join(".hermes").exists(),
            "gemini-cli" => home.join(".gemini").exists(),
            "antigravity" => {
                #[cfg(target_os = "macos")]
                {
                    Path::new("/Applications/Antigravity.app").exists()
                }
                #[cfg(not(target_os = "macos"))]
                {
                    home.join(".gemini/config").exists()
                }
            }
            "kiro" => {
                #[cfg(target_os = "macos")]
                {
                    Path::new("/Applications/Kiro.app").exists() || home.join(".kiro").exists()
                }
                #[cfg(not(target_os = "macos"))]
                {
                    home.join(".kiro").exists()
                }
            }
            // Grok CLI — ~/.grok only. Do not treat /Applications/Grok Bot.app
            // (Anysphere) as this client.
            "grok" => home.join(".grok").exists(),
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "detected_tests.rs"]
mod tests;
