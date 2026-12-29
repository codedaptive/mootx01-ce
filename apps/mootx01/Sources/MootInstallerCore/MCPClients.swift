// MCPClients.swift
//
// The client registry: the source of truth for which MCP clients the
// installer touches, where each config lives, the per-client servers key
// and entry shape, and format-aware wired detection. The merge engine
// itself is Installer.swift.
//
// Supported clients (12): Claude Desktop, Claude Code, Cursor, Cline, Continue,
// Codex (Desktop & CLI), Opencode, Hermes, Gemini CLI, Antigravity, Kiro, Grok CLI.
//
// Transport: every client uses native HTTP (supportsLocalHTTP: true) where
// their config schema accepts a local HTTP url, or the proxy bridge
// (useProxyBridge: true) where a stdio command entry is required. No client
// defaults to bare stdio (isHeadlessStdio). `install --no-daemon` is the
// explicit direct-stdio override for users who do not want a resident listener.
//
// Entry transport is PER-CLIENT (see bounded loopback HTTP): HTTP clients are
// wired to the resident daemon's loopback endpoint so concurrent clients share
// the one running daemon + autonomic governor. Claude Desktop uses the native proxy
// subcommand (`mootx01 proxy`) so its calls execute inside
// the resident daemon with full telemetry and single-writer semantics;
// the installed binary is reused, no Node.js or npx required.
//
// Each client carries a `detectPath` that the installer probes before
// touching any config. Clients not found on the machine are skipped,
// preventing orphaned config entries for software the user hasn't installed.
//
// MCPClient, MCPServerEntry and MCPServerEntryBuilder each have a file of
// their own; the `supported` table is in MCPClients+Supported.swift.

import Foundation

public enum MCPClients {

    /// The canonical server-name key for a **direct** (non-plugin) MCP
    /// entry. Picked so a user reading `mcpServers` in any client
    /// immediately recognizes which server is which — and so the
    /// installer's merge can replace a prior install in place rather
    /// than appending duplicates.
    public static let serverName: String = "mootx01"

    /// The server-name key inside a generated **plugin package**'s MCP
    /// manifest. In PLUGIN mode Claude Code registers the server under
    /// `"memory"`, giving tools the `mcp__plugin_mootx01_memory__*` prefix.
    /// Direct installs (Cursor, Codex, Gemini, Continue) continue to use
    /// `serverName` (`"mootx01"`), so the two install paths carry distinct
    /// prefixes.
    ///
    /// The generated packages are the authority for this value; it is
    /// mirrored here so the installer has one place to read it instead
    /// of a literal at each call site. `PluginPackageShapeTests` asserts
    /// the mirror still matches what the packager emits.
    public static let pluginServerName: String = "memory"
}
