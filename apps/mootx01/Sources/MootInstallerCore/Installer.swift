// Installer.swift
//
// Config-merge logic: writes the mootx01 MCP server entry into each
// selected client's config file.
//
// JSON clients (Claude Desktop, Claude Code, Cursor, Cline, opencode, Gemini
// CLI, Kiro, Antigravity, and others):
//   Reads the existing config and merges the appropriate entry shape. Most
//   clients use `mcpServers.<name>`; opencode uses top-level `mcp`; HTTP
//   clients use `{"type":"http","url":...}`; opencode uses `{"type":"remote",...}`.
//   Writes back atomically; a second run with the same config leaves the file
//   byte-identical.
//
// Continue (YAML):
//   Continue's per-server MCP config lives at .continue/mcpServers/mootx01.yaml.
//   The YAML is a simple two-key object; we write it directly rather than
//   round-tripping a full YAML parser.
//
// TOML clients (Codex Desktop & CLI, Grok CLI):
//   Codex uses ~/.codex/config.toml (shared by CLI and Desktop). Grok CLI uses
//   ~/.grok/config.toml with the same `[mcp_servers.mootx01]` + `url` shape.
//   The installer merges that table with a line-based pass that preserves all
//   unrelated content (other tables, top-level keys), rather than writing JSON
//   into a TOML file, which would corrupt it.
//   Install dispatches on the config file extension so a .toml never reaches
//   the JSON writer.
//
// Local mode (--location local):
//   For Claude Code only, the target path switches from `~/.claude.json` to
//   `.mcp.json` in the working directory. All other clients are global-only.
//
// MOOT.md instructions file:
//   After wiring clients, the installer writes a brief MOOT.md into the
//   Claude Code instructions path so agents know MOOT is available.

import Foundation

/// Writes and removes MCP server config entries for each supported client.
public enum Installer {

    // MARK: - Config URL resolution

    static func resolveConfigURL(
        client: MCPClient,
        homeDirectory: URL,
        workingDirectory: URL,
        local: Bool
    ) -> URL {
        // Local mode: Claude Code only (localConfigPath is non-nil).
        if local, let localPath = client.localConfigPath {
            return workingDirectory.appendingPathComponent(localPath, isDirectory: false)
        }
        return client.resolvedConfigURL(homeDirectory: homeDirectory)
    }
}
