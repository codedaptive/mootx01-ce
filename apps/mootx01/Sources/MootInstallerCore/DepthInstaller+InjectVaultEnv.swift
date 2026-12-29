// DepthInstaller+InjectVaultEnv.swift
//
// Injects the vault-off env into a command-shaped plugin MCP entry.

import Foundation

extension DepthInstaller {
    /// Inject
    /// `env.MOOTX01_VAULT=0` into the `mcpServers.<pluginServerName>` entry
    /// of a plugin package's MCP manifest — this runs only over the files
    /// `installPlugin` materialises, so the key is the plugin-package key
    /// (`MCPClients.pluginServerName`), never the direct-entry
    /// `MCPClients.serverName`. The two differ deliberately; see
    /// `MCPClients.swift`.
    ///
    /// The patch applies ONLY when that entry is command/stdio-shaped
    /// (carries a `command` key: the proxy-bridge fallback for a host whose
    /// schema cannot express HTTP). An HTTP-shaped entry (`type`/`url`, no
    /// `command`) is left untouched: the resident daemon is the actual MCP
    /// server for HTTP transport, so client-side env on the entry is never
    /// read by anything — the vault posture for HTTP hosts is carried
    /// entirely by the daemon's own launchd/systemd/Task-Scheduler
    /// environment, wired independently at daemon-registration time
    /// (`InstallCommand.swift`'s `daemonEnv`). Injecting a client-side env block there would be
    /// pure noise — worse, it could read as "vault-off applied" when it did
    /// nothing.
    ///
    /// Also returns `contents` unchanged for non-`.json` files and JSON
    /// files without an `mcpServers` declaration (plugin-metadata files:
    /// author/description only).
    ///
    /// On parse failure or re-serialisation failure the original content is
    /// returned so the host tool can surface the error rather than silently
    /// dropping the file.
    static func injectVaultEnv(in contents: String, rel: String) -> String {
        // Fast-path: non-JSON files and JSON files without a server declaration.
        guard rel.hasSuffix(".json"), contents.contains("\"mcpServers\"") else { return contents }
        guard let data = contents.data(using: .utf8),
              var root = (try? JSONSerialization.jsonObject(with: data)) as? [String: Any],
              var servers = root["mcpServers"] as? [String: Any],
              var server = servers[MCPClients.pluginServerName] as? [String: Any]
        else { return contents }

        // HTTP-shaped entry (no `command` key) — client-side env is inert;
        // skip it. Only command/stdio entries (the proxy bridge)
        // read their own env at all.
        guard server["command"] != nil else { return contents }

        // Merge MOOTX01_VAULT=0 into the existing env block or create a new one.
        var env = server["env"] as? [String: Any] ?? [:]
        env["MOOTX01_VAULT"] = "0"
        server["env"] = env
        servers[MCPClients.pluginServerName] = server
        root["mcpServers"] = servers

        guard let patched = try? JSONSerialization.data(
            withJSONObject: root,
            options: [.prettyPrinted, .sortedKeys]
        ), let str = String(data: patched, encoding: .utf8) else { return contents }
        return str.hasSuffix("\n") ? str : str + "\n"
    }
}
