//! `supported`: the client registry in picker order, with its per-platform config paths.

use super::{ConfigFormat, McpClient};

/// The supported client registry, in picker order.
pub fn supported() -> Vec<McpClient> {
    use ConfigFormat::*;
    let c = |id, display_name, config_rel, format, http, typed, proxy| McpClient {
        id,
        display_name,
        config_rel,
        format,
        supports_local_http: http,
        http_entry_includes_type: typed,
        use_proxy_bridge: proxy,
    };
    vec![
        // Claude Desktop — config schema requires a stdio command entry; proxy
        // routes frames through the resident daemon.
        c("claude-desktop", "Claude Desktop", claude_desktop_rel(), Json, false, false, true),
        c("claude-code", "Claude Code", Some(".claude.json"), Json, true, true, false),
        // Cursor infers HTTP from a bare url.
        c("cursor", "Cursor", Some(".cursor/mcp.json"), Json, true, false, false),
        c("cline", "Cline", cline_rel(), Json, true, true, false),
        // Continue — per-server YAML file (type: streamable-http).
        c("continue", "Continue (VS Code / JetBrains)", Some(".continue/mcpServers/mootx01.yaml"), Yaml, true, false, false),
        // Codex CLI and Codex Desktop share ~/.codex/config.toml — one entry
        // wires both. TOML url field; no explicit type field needed.
        c("codex", "Codex (Desktop & CLI)", Some(".codex/config.toml"), Toml, true, false, false),
        // opencode — top-level "mcp" key, {type:"remote",url} entries
        // (schema-verified); config_path prefers opencode.jsonc when present.
        c("opencode", "Opencode", Some(".config/opencode/opencode.json"), Json, true, true, false),
        // Hermes — YAML url field.
        c("hermes", "Hermes", Some(".hermes/config.yaml"), Yaml, true, false, false),
        c("gemini-cli", "Gemini CLI", Some(".gemini/settings.json"), Json, true, false, false),
        // Antigravity — the Swift reference writes a bare "url" entry, and the Rust
        // port matches it for conformance. Whether Antigravity reads a "serverUrl"
        // key instead is unverified; no published contract settles it.
        c("antigravity", "Antigravity", Some(".gemini/config/mcp_config.json"), Json, true, false, false),
        c("kiro", "Kiro", Some(".kiro/settings/mcp.json"), Json, true, false, false),
        // Grok CLI — xAI terminal agent. TOML url field, same shape as Codex.
        // Detected via ~/.grok only (not /Applications/Grok Bot.app).
        c("grok", "Grok CLI", Some(".grok/config.toml"), Toml, true, false, false),
    ]
}

#[cfg(target_os = "macos")]
fn claude_desktop_rel() -> Option<&'static str> {
    Some("Library/Application Support/Claude/claude_desktop_config.json")
}
#[cfg(target_os = "windows")]
fn claude_desktop_rel() -> Option<&'static str> {
    // %APPDATA% = <home>\AppData\Roaming
    Some("AppData/Roaming/Claude/claude_desktop_config.json")
}
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn claude_desktop_rel() -> Option<&'static str> {
    None // No Linux build of Claude Desktop.
}

#[cfg(target_os = "macos")]
fn cline_rel() -> Option<&'static str> {
    Some("Library/Application Support/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json")
}
#[cfg(target_os = "windows")]
fn cline_rel() -> Option<&'static str> {
    Some("AppData/Roaming/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json")
}
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn cline_rel() -> Option<&'static str> {
    Some(".config/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json")
}

#[cfg(test)]
#[path = "supported_tests.rs"]
mod tests;
