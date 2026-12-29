// Installer+MergeIntoJSONConfig.swift
//
// Merges the mootx01 MCP entry into a JSON client config.

import Foundation

extension Installer {
    /// Merge the mootx01 MCP entry into a JSON config file at an absolute path.
    /// Used for both native client configs and Parall-instance configs.
    ///
    /// Reads the existing JSON (or starts from `{}` if the file does not exist or
    /// is empty), sets `mcpServers[client.serverName]` to the entry appropriate
    /// for this client's transport, and writes the result back atomically.
    ///
    /// The entry shape follows the same logic as `install()`:
    ///   - supportsLocalHTTP → `{"type":"http","url":daemonURL}` or `{"url":daemonURL}`
    ///   - useProxyBridge    → `{"command":proxySymlinkPath,"env":{}}` (bare command, no args —
    ///                         ArgvDispatch maps argv0 "mootx01-proxy" to the proxy subcommand)
    ///   - isHeadlessStdio  → `{"command":binaryPath,"args":[],"env":{}}` (not used for any
    ///                         current client but included for completeness)
    ///
    /// - Parameters:
    ///   - configURL: Absolute URL of the JSON config file to update.
    ///   - client:    The MCPClient whose transport config determines the entry shape.
    ///   - binaryPath: Absolute path of the placed mootx01 binary.
    ///   - daemonURL:  The resident daemon HTTP endpoint (e.g. "http://127.0.0.1:4242").
    /// - Throws: JSON decode/encode errors or filesystem write errors.
    public static func mergeIntoJSONConfig(
        at configURL: URL,
        client: MCPClient,
        binaryPath: String,
        daemonURL: String,
        directStdio: Bool = false,
        vaultOff: Bool = false
    ) throws {
        let entry: [String: Any]
        var stdioEnvironment = ["MOOTX01_HTTP_PORT": ""]
        if vaultOff {
            stdioEnvironment["MOOTX01_VAULT"] = "0"
        }
        if directStdio && client.id == "opencode" {
            // OpenCode's local MCP schema uses a command array and
            // `environment`, rather than the standard command/args/env shape.
            var local: [String: Any] = [
                "type": "local",
                "command": [binaryPath, "serve"],
            ]
            local["environment"] = stdioEnvironment
            entry = local
        } else if directStdio {
            entry = [
                "command": binaryPath,
                "args": ["serve"],
                "env": stdioEnvironment,
            ]
        } else if client.id == "opencode" && client.supportsLocalHTTP {
            // Schema-verified (https://opencode.ai/config.json, McpRemoteConfig):
            // remote servers are { "type": "remote", "url": … } under the
            // top-level "mcp" key — not the mcpServers/"http" convention.
            // This is OpenCode's default shared-resident path. The direct stdio
            // override is handled above with its documented local schema.
            entry = ["type": "remote", "url": daemonURL]
        } else if client.supportsLocalHTTP {
            entry = client.httpEntryIncludesType
                ? ["type": "http", "url": daemonURL]
                : ["url": daemonURL]
        } else if client.useProxyBridge {
            // Use the proxy symlink (`mootx01-proxy`) as the bare command — no
            // `args` needed because ArgvDispatch routes argv0 "mootx01-proxy" to
            // the `proxy` subcommand automatically. This form works for clients
            // whose config schema cannot express a separate args array and is
            // cleaner than the two-token {"command":…,"args":["proxy"]} form.
            // The symlink is placed in the same directory as the binary by
            // `placeBinary()` so Bundle.main resource resolution is identical.
            let proxyPath = Self.proxyBinaryPath(from: binaryPath)
            entry = ["command": proxyPath,
                     "env": [:] as [String: String]]
        } else {
            // Headless stdio: client spawns an ephemeral serve process per call.
            // No telemetry, no moot-mgr monitoring, no single-writer guarantee.
            entry = ["command": binaryPath, "args": [], "env": [:] as [String: String]]
        }

        var root: [String: Any]
        if FileManager.default.fileExists(atPath: configURL.path) {
            let data = try Data(contentsOf: configURL).strippingLeadingUTF8BOM
            let isBlank = data.isEmpty ||
                String(decoding: data, as: UTF8.self)
                    .trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            if isBlank {
                // Empty or whitespace-only file: safe to treat as a new config.
                root = [:]
            } else if let parsed = try? JSONSerialization.jsonObject(with: data) as? [String: Any] {
                root = parsed
            } else {
                // The file exists and has content but is not a JSON object. Falling back
                // to `{}` would overwrite it and destroy the user's config (including any
                // non-JSON config mis-routed here), so refuse and surface the problem.
                throw InstallerError.malformedConfig(
                    path: configURL.path,
                    detail: "existing file is not valid JSON; refusing to overwrite it. Inspect or remove the file, then re-run."
                )
            }
        } else {
            root = [:]
        }

        // Merge in place: root[<serversKey>]["mootx01"] = entry (stdio command
        // entry, or an HTTP {type?,url} entry — built above per client
        // transport). The servers key is per-client: opencode uses "mcp",
        // every other JSON client uses "mcpServers".
        let serversKey = client.jsonServersKey
        var mcpServers = root[serversKey] as? [String: Any] ?? [:]
        mcpServers[client.serverName] = entry
        root[serversKey] = mcpServers

        let dir = configURL.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let data = try JSONSerialization.data(
            withJSONObject: root,
            options: [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        )
        try data.write(to: configURL, options: .atomic)
    }
}
