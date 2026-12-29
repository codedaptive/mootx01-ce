// MCPClients+Supported.swift
//
// One property initializer of 161 lines (the client registry table), kept whole
// under the small-files conversion's no-logic-change rule.

import Foundation

extension MCPClients {

    /// Clients the installer wires up on macOS. Order is fixed so the
    /// progress output is stable.
    ///
    /// Detection probes:
    ///   Claude Desktop  → /Applications/Claude.app (macOS app bundle)
    ///   Claude Code     → .claude.json (config file written on first login)
    ///   Cursor          → /Applications/Cursor.app (macOS app bundle)
    ///   Cline           → .vscode/extensions (VS Code extensions dir; isPresent
    ///                     scans for saoudrizwan.claude-dev-* prefix)
    ///   Continue        → .continue (config directory written on first launch)
    ///   Codex (Desk&CLI)→ .codex (shared config dir; macOS also /Applications/Codex.app)
    ///   Opencode        → .config/opencode (config directory)
    ///   Hermes          → .hermes (config directory created on install)
    ///   Gemini CLI      → .gemini (config directory created on first run)
    ///   Antigravity     → /Applications/Antigravity.app (macOS app bundle)
    ///   Kiro            → /Applications/Kiro.app (macOS app bundle)
    ///   Grok CLI        → .grok (config directory created on first CLI run)
    public static let supported: [MCPClient] = [
        // Transport per client (see bounded loopback HTTP): clients are wired to the resident
        // daemon over HTTP where their config schema accepts a local HTTP/url entry, so
        // concurrent clients share the one running daemon + autonomic governor. Claude Desktop
        // uses the native proxy subcommand (`mootx01 proxy`) — its
        // config schema requires a stdio command entry, and the proxy routes each
        // JSON-RPC frame through the resident daemon so telemetry fires and a single
        // writer holds the estate (no second `mootx01 serve` process).
        MCPClient(
            id: "claude-desktop",
            displayName: "Claude Desktop",
            configPath: "Library/Application Support/Claude/claude_desktop_config.json",
            serverName: serverName,
            detectPath: "/Applications/Claude.app",
            supportsLocalHTTP: false,  // config schema requires stdio command entry
            useProxyBridge: true       // proxy routes frames through the resident daemon
        ),
        MCPClient(
            id: "claude-code",
            displayName: "Claude Code",
            configPath: ".claude.json",
            serverName: serverName,
            // Presence is probed through this config file, not the `claude` binary.
            detectPath: ".claude.json",
            // Claude Code supports project-local MCP config via .mcp.json in
            // the project root. Other clients are global-only (nil).
            localConfigPath: ".mcp.json",
            supportsLocalHTTP: true,
            httpEntryIncludesType: true  // {"type":"http","url":...}
        ),
        MCPClient(
            id: "cursor",
            displayName: "Cursor",
            configPath: ".cursor/mcp.json",
            serverName: serverName,
            detectPath: "/Applications/Cursor.app",
            supportsLocalHTTP: true,
            httpEntryIncludesType: false  // Cursor infers HTTP from a bare url
        ),
        MCPClient(
            id: "cline",
            displayName: "Cline",
            configPath: "Library/Application Support/Code/User/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json",
            serverName: serverName,
            // detectPath is the parent directory; isPresent enumerates it
            // for a saoudrizwan.claude-dev-* prefix (see isPresent implementation).
            detectPath: ".vscode/extensions",
            supportsLocalHTTP: true,
            httpEntryIncludesType: true  // {"type":"http","url":...}
        ),
        MCPClient(
            id: "continue",
            displayName: "Continue (VS Code / JetBrains)",
            configPath: ".continue/mcpServers/mootx01.yaml",
            serverName: serverName,
            detectPath: ".continue",
            supportsLocalHTTP: true
        ),

        // Codex (Desktop & CLI) — Codex CLI and Codex Desktop share
        // ~/.codex/config.toml, so a single entry wires both.
        // Detection: ~/.codex directory created on first CLI run; macOS also
        // accepts /Applications/Codex.app for the standalone Desktop app.
        // Source: developers.openai.com/codex/mcp
        MCPClient(
            id: "codex",
            displayName: "Codex (Desktop & CLI)",
            configPath: ".codex/config.toml",
            serverName: serverName,
            detectPath: ".codex",
            supportsLocalHTTP: true,
            httpEntryIncludesType: false  // TOML url field; no explicit type needed
        ),

        // Opencode — open-source terminal coding assistant (sst/opencode).
        // Config: ~/.config/opencode/opencode.json OR opencode.jsonc
        // (resolvedConfigURL prefers .jsonc when present). Schema-verified
        // against https://opencode.ai/config.json (McpRemoteConfig): entries
        // are {"type": "remote", "url": …} under the top-level "mcp" key —
        // NOT mcpServers/"http".
        MCPClient(
            id: "opencode",
            displayName: "Opencode",
            configPath: ".config/opencode/opencode.json",
            serverName: serverName,
            detectPath: ".config/opencode",
            supportsLocalHTTP: true,
            httpEntryIncludesType: true  // shape overridden in mergeIntoJSONConfig: {"type":"remote","url"}
        ),

        // Hermes — NousResearch AI coding assistant (Python CLI tool).
        // Config: ~/.hermes/config.yaml on POSIX; resolution is HERMES_HOME
        // env override → platform default, per
        // hermes_constants._get_platform_default_hermes_home (source-grounded;
        // parser-verified on macOS and Windows). resolvedConfigURL honors
        // HERMES_HOME.
        MCPClient(
            id: "hermes",
            displayName: "Hermes",
            configPath: ".hermes/config.yaml",
            serverName: serverName,
            detectPath: ".hermes",
            supportsLocalHTTP: true,
            httpEntryIncludesType: false  // YAML url field; no explicit type needed
        ),

        // Gemini CLI — Google's Gemini terminal agent.
        // Config: ~/.gemini/settings.json (mcpServers.<name>.url for HTTP transport).
        // Source: geminicli.com/docs/tools/mcp-server/
        MCPClient(
            id: "gemini-cli",
            displayName: "Gemini CLI",
            configPath: ".gemini/settings.json",
            serverName: serverName,
            detectPath: ".gemini",
            supportsLocalHTTP: true,
            httpEntryIncludesType: false  // bare url field; Gemini CLI infers HTTP from url
        ),

        // Antigravity — Google's standalone macOS AI IDE.
        // Config: ~/.gemini/config/mcp_config.json (mcpServers.<name>.serverUrl for HTTP;
        // note: uses "serverUrl" key, not "url"). Detected via app bundle.
        // Source: docs.cloud.google.com/data-cloud-extension/antigravity
        MCPClient(
            id: "antigravity",
            displayName: "Antigravity",
            configPath: ".gemini/config/mcp_config.json",
            serverName: serverName,
            detectPath: "/Applications/Antigravity.app",
            supportsLocalHTTP: true,
            httpEntryIncludesType: false  // Antigravity uses "serverUrl" key (non-standard)
        ),

        // Kiro — Amazon's AI IDE (macOS app).
        // Config: ~/.kiro/settings/mcp.json (mcpServers.<name>.url for remote HTTP).
        // Source: kiro.dev/docs/mcp/configuration/
        MCPClient(
            id: "kiro",
            displayName: "Kiro",
            configPath: ".kiro/settings/mcp.json",
            serverName: serverName,
            detectPath: "/Applications/Kiro.app",
            supportsLocalHTTP: true,
            httpEntryIncludesType: false  // bare url field; Kiro accepts url for remote servers
        ),

        // Grok CLI — xAI's terminal coding assistant.
        // Config: ~/.grok/config.toml (TOML, same shape as Codex).
        // Detection: ~/.grok directory created on first CLI run.
        // Do NOT treat /Applications/Grok Bot.app as this client — that is a
        // different Anysphere product.
        MCPClient(
            id: "grok",
            displayName: "Grok CLI",
            configPath: ".grok/config.toml",
            serverName: serverName,
            detectPath: ".grok",
            supportsLocalHTTP: true,
            httpEntryIncludesType: false  // TOML url field; no explicit type needed
        ),
    ]
}
