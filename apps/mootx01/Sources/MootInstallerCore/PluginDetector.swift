// PluginDetector.swift
//
// MCP connection ownership: Claude Code plugin detection. Overview: MCPEntryOwnership.swift.

import Foundation

/// Detects whether a Claude-Code-family plugin is installed, by reading the
/// user's own plugin registry. Read-only — never writes.
public enum PluginDetector {
    /// Maps a client id to the plugin registry id that owns its daemon
    /// connection: `installed_plugins.json`'s top-level key for Claude Code,
    /// and `config.toml` plus the package cache for Codex. Both shipped plugins
    /// own the same daemon connection, so an installer-written direct MCP entry
    /// must not coexist with either. Mootx01-Setup consumes this table, which is
    /// why it is public. A client absent from the table never owns a connection.
    public static let pluginOwnedClients: [String: String] = [
        "claude-code": "mootx01@mootx01",
        "codex": "mootx01@mootx01",
    ]

    /// Returns `true` when `pluginID` (e.g. `"mootx01@mootx01"`) has at
    /// least one installed entry in `~/.claude/plugins/installed_plugins.json`.
    ///
    /// Shape (Claude Code, verified against a real installation):
    /// `{"version":2,"plugins":{"<id>":[{"scope":"user","installPath":...,
    /// "version":"1.0.11", ...}]}}`. Absence of the file, an empty entry
    /// array, or any decode failure all mean "not installed" — the caller
    /// falls back to normal direct wiring.
    ///
    /// - Parameter homeDirectory: user's home directory. Inject in tests —
    ///   SAFETY: never point this at the real `~/.claude` in a test; use an
    ///   injected temp home (see InstallerTests' pattern).
    public static func isPluginInstalled(pluginID: String, homeDirectory: URL) -> Bool {
        installedEntry(pluginID: pluginID, homeDirectory: homeDirectory) != nil
    }

    /// Returns `true` when `pluginID` is enabled in
    /// `~/.claude/settings.json`'s `enabledPlugins` map.
    ///
    /// Claude Code tracks installation and enablement SEPARATELY:
    /// `installed_plugins.json` records what is present; `settings.json`
    /// carries `"enabledPlugins": {"<id>": true/false, ...}` recording what
    /// is actually active. An installed-but-disabled plugin does NOT own
    /// the MCP connection — treating "installed" alone as "owns the
    /// connection" would make `mootx01 install` silently strip the
    /// client's only working direct entry out from under it, leaving no
    /// connection at all.
    ///
    /// Fails CLOSED toward "not enabled": an absent file, absent
    /// `enabledPlugins` key, absent entry for `pluginID`, or any decode
    /// failure all return `false` — the safer direction, since the caller
    /// uses this to decide whether to skip/remove the direct entry, and
    /// keeping a redundant direct entry is far less harmful than removing
    /// the client's only connection.
    ///
    /// - Parameter homeDirectory: user's home directory. Inject in tests —
    ///   SAFETY: never point this at the real `~/.claude` in a test.
    public static func isPluginEnabled(pluginID: String, homeDirectory: URL) -> Bool {
        let path = homeDirectory.appendingPathComponent(".claude/settings.json", isDirectory: false)
        guard let data = try? Data(contentsOf: path),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let enabled = root["enabledPlugins"] as? [String: Any]
        else { return false }
        return (enabled[pluginID] as? Bool) == true
    }

    /// True when the plugin both HAS an installed entry and IS enabled —
    /// the combined condition that actually means "this plugin owns the
    /// MCP connection right now" (plugin-owned MCP connections).
    /// Callers deciding whether to skip/remove a direct entry must use
    /// this, not `isPluginInstalled` alone.
    public static func ownsConnection(pluginID: String, homeDirectory: URL) -> Bool {
        isPluginInstalled(pluginID: pluginID, homeDirectory: homeDirectory)
            && isPluginEnabled(pluginID: pluginID, homeDirectory: homeDirectory)
    }

    /// Per-client ownership check: looks `clientID` up in `pluginOwnedClients`
    /// and asks that client's own host registry. Codex dispatches to
    /// `ownsCodexConnection` (config.toml plus the package cache); any other
    /// mapped client dispatches to `ownsConnection` (installed_plugins.json plus
    /// settings.json). An unmapped client returns `false`.
    public static func ownsConnection(clientID: String, homeDirectory: URL) -> Bool {
        guard let pluginID = pluginOwnedClients[clientID] else { return false }
        if clientID == "codex" {
            return ownsCodexConnection(pluginID: pluginID, homeDirectory: homeDirectory)
        }
        return ownsConnection(pluginID: pluginID, homeDirectory: homeDirectory)
    }

    /// Returns the installed plugin manifest version (e.g. `"1.0.15"`) from
    /// the first entry for `pluginID`, or `nil` when not installed. Used by
    /// the daemon's version-skew advisory to compare the
    /// plugin's declared version against the running binary's version.
    public static func installedVersion(pluginID: String, homeDirectory: URL) -> String? {
        installedEntry(pluginID: pluginID, homeDirectory: homeDirectory)?["version"] as? String
    }

    /// True only when `~/.claude/settings.json` records an EXPLICIT
    /// `enabledPlugins[pluginID] = false`. An absent file, absent map or
    /// absent entry is not a recorded decision and reads `false` here —
    /// this answers "did the user turn it off", not "is it on", which is
    /// `isPluginEnabled`'s question. The cache refresh reads this before it
    /// reinstalls and puts the disable back afterwards.
    public static func recordedPluginDisable(pluginID: String, homeDirectory: URL) -> Bool {
        let path = homeDirectory.appendingPathComponent(".claude/settings.json", isDirectory: false)
        guard let data = try? Data(contentsOf: path),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let enabled = root["enabledPlugins"] as? [String: Any]
        else { return false }
        return (enabled[pluginID] as? Bool) == false
    }

    static func installedEntry(pluginID: String, homeDirectory: URL) -> [String: Any]? {
        let path = homeDirectory
            .appendingPathComponent(".claude/plugins/installed_plugins.json", isDirectory: false)
        guard let data = try? Data(contentsOf: path),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let plugins = root["plugins"] as? [String: Any],
              let entries = plugins[pluginID] as? [Any],
              let first = entries.first as? [String: Any]
        else { return nil }
        return first
    }
}
