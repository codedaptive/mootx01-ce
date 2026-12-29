// MCPClient.swift
//
// MCP client registry: one MCP client the installer targets. Overview: MCPClients.swift.

import Foundation

/// One MCP client the installer targets. The `configPath` is the
/// macOS-relative path the installer merges the entry into;
/// `serverName` is the key used inside the JSON config's
/// `mcpServers` object.
///
/// `detectPath` is the probe path used by `isPresent` to decide
/// whether the client is installed. `nil` means always-wire.
///
/// `localConfigPath` is the relative filename used when the installer
/// is run with `--local`. Only Claude Code has a non-nil value
/// (`.mcp.json`) because it is the only supported client that accepts
/// a project-scoped config. All other clients remain global-only.
public struct MCPClient: Sendable, Equatable {
    public let id: String
    public let displayName: String
    /// Path relative to the user's home directory. Resolved by the
    /// installer; not used by the Swift code at runtime.
    public let configPath: String
    /// Server-name key inside the client's `mcpServers` map. All
    /// clients use the same name so a user with multiple clients
    /// sees the same MOOT in each.
    public let serverName: String
    /// Detection probe path used by `isPresent`.
    /// Absolute paths (starting with "/") are checked directly.
    /// Relative paths are resolved against the user's home directory.
    /// `nil` means always-wire (skip detection).
    public let detectPath: String?
    /// Relative filename for project-local wiring via `--local`.
    /// Non-nil only for Claude Code (`.mcp.json`). All other clients
    /// are global-only and have `nil` here; the installer skips the
    /// local-mode substitution for them.
    public let localConfigPath: String?

    /// Whether this client accepts a LOCAL HTTP MCP endpoint in its config, so
    /// the installer wires it to the resident daemon over HTTP (sharing the one
    /// running daemon + autonomic governor) instead of a stdio `command` entry.
    /// `false` → stdio command entry (e.g. Claude Desktop, whose config schema
    /// requires a command/args entry — the proxy bridge handles daemon routing).
    /// See bounded loopback HTTP.
    ///
    /// A `true` here makes the default installer path write the fixed
    /// `http://127.0.0.1:4242` endpoint so supported clients share one resident
    /// writer, governor, and telemetry stream. `install --no-daemon` overrides
    /// this per install and writes a direct stdio command entry without changing
    /// the registry's default transport.
    public let supportsLocalHTTP: Bool

    /// For JSON HTTP clients, whether the entry carries an explicit
    /// `"type": "http"` field. Claude Code and Cline require it; Cursor infers
    /// HTTP from a bare `url`. Ignored for stdio clients and for Continue (YAML,
    /// handled separately). See bounded loopback HTTP.
    public let httpEntryIncludesType: Bool

    /// Whether this client should be wired via the native proxy subcommand
    /// (`mootx01 proxy`) instead of a bare `mootx01 serve`
    /// stdio entry. True for Claude Desktop, which cannot accept a direct HTTP
    /// URL in its config but gains single-writer and telemetry when routed
    /// through the resident daemon via the proxy. The installer writes
    /// `["command": binaryPath, "args": ["proxy"]]`.
    /// Clients with supportsLocalHTTP: true use the HTTP entry instead; the
    /// proxy flag is only consulted for non-HTTP clients.
    public let useProxyBridge: Bool

    /// True when this client uses the bare stdio entry (no proxy bridge, no HTTP).
    /// In this mode the client spawns its own ephemeral serve process on each
    /// invocation rather than routing through the resident daemon.
    /// Statistics and monitoring are NOT available in this mode; the client
    /// is invisible to moot-mgr. Use only for lightweight headless or embedded
    /// scenarios where the resident daemon is intentionally absent.
    ///
    /// No current entry in `MCPClients.supported` defaults to headless stdio
    /// (all supported clients use HTTP or the proxy bridge). `install
    /// --no-daemon` explicitly overrides that default and writes `mootx01
    /// serve` command entries for the selected clients.
    public var isHeadlessStdio: Bool {
        !supportsLocalHTTP && !useProxyBridge
    }

    public init(
        id: String,
        displayName: String,
        configPath: String,
        serverName: String,
        detectPath: String? = nil,
        localConfigPath: String? = nil,
        supportsLocalHTTP: Bool = false,
        httpEntryIncludesType: Bool = false,
        useProxyBridge: Bool = false
    ) {
        self.id = id
        self.displayName = displayName
        self.configPath = configPath
        self.serverName = serverName
        self.detectPath = detectPath
        self.localConfigPath = localConfigPath
        self.supportsLocalHTTP = supportsLocalHTTP
        self.httpEntryIncludesType = httpEntryIncludesType
        self.useProxyBridge = useProxyBridge
    }

    /// Returns `true` if this client appears to be installed on the machine.
    ///
    /// - For clients with a `nil` detectPath, always returns `true` (always-wire semantics).
    /// - For absolute detectPaths (e.g. `/Applications/Claude.app`), checks the path directly.
    /// - For relative detectPaths, resolves against `homeDirectory`.
    /// - Cline is a VS Code extension: its detectPath is the extensions directory,
    ///   and presence is confirmed by finding any entry with the `saoudrizwan.claude-dev-` prefix.
    public func isPresent(homeDirectory: URL) -> Bool {
        guard let detectPath else { return true }

        let resolved: URL
        if detectPath.hasPrefix("/") {
            resolved = URL(fileURLWithPath: detectPath)
        } else {
            resolved = homeDirectory.appendingPathComponent(detectPath)
        }

        if id == "cline" {
            // Cline is a VS Code extension installed under ~/.vscode/extensions/.
            // There is no single stable path — the directory name includes the
            // version number (e.g. saoudrizwan.claude-dev-4.1.0), so we enumerate
            // the extensions directory and look for any entry with that prefix.
            guard let contents = try? FileManager.default.contentsOfDirectory(atPath: resolved.path) else {
                return false
            }
            return contents.contains { $0.hasPrefix("saoudrizwan.claude-dev-") }
        }

        return FileManager.default.fileExists(atPath: resolved.path)
    }
}
