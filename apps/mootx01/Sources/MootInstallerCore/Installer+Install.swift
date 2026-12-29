// Installer+Install.swift
//
// Wires the mootx01 MCP server into one client's config file.

import Foundation

extension Installer {
    /// Wire the mootx01 MCP server into a client's config file.
    ///
    /// - Parameters:
    ///   - client: the client to configure.
    ///   - binaryPath: absolute path to the `mootx01` binary.
    ///   - homeDirectory: user's home directory.
    ///   - workingDirectory: CWD at install time (for --local Claude Code).
    ///   - local: when true and client is Claude Code, write to `.mcp.json`
    ///     in `workingDirectory` instead of the global config.
    /// - Throws: filesystem or JSON errors.
    public static func install(
        client: MCPClient,
        binaryPath: String,
        daemonURL: String,
        homeDirectory: URL,
        workingDirectory: URL,
        local: Bool,
        directStdio: Bool = false,
        vaultOff: Bool = false
    ) throws {
        let configURL = resolveConfigURL(
            client: client,
            homeDirectory: homeDirectory,
            workingDirectory: workingDirectory,
            local: local
        )

        // §4.2: timestamped backup of any existing config before modification.
        try backupExisting(at: configURL)

        if client.id == "continue" {
            // HTTP-capable → streamable-http YAML pointing at the daemon; else
            // the stdio command entry.
            try installContinue(
                configURL: configURL,
                binaryPath: binaryPath,
                httpURL: !directStdio && client.supportsLocalHTTP ? daemonURL : nil,
                vaultOff: vaultOff
            )
        } else {
            // HTTP, proxy-bridge, and headless-stdio entry shapes are determined
            // by the client's transport flags; mergeIntoJSONConfig selects the
            // correct shape and writes the config atomically.
            if directStdio {
                // Direct stdio mode: the client spawns an ephemeral serve process
                // rather than targeting a resident HTTP endpoint. If an existing
                // resident owns the same estate, `serve` deliberately forwards to
                // it over loopback instead of opening a second writer.
                print("  ⓘ \(client.displayName): direct stdio mode — no resident service will be registered; stop any existing resident for socket-free MCP operation.")
            } else if client.isHeadlessStdio {
                print("  ⚠︎ \(client.displayName): lightweight headless mode — statistics and monitoring are not available in this configuration.")
            }
            // Dispatch on the config file format. Writing a JSON body into a
            // non-JSON config silently corrupts it, so each format has its own
            // merge path and an unknown format is refused rather than clobbered.
            switch configURL.pathExtension.lowercased() {
            case "toml":
                try mergeIntoTOMLConfig(
                    at: configURL,
                    client: client,
                    binaryPath: binaryPath,
                    daemonURL: daemonURL,
                    directStdio: directStdio,
                    vaultOff: vaultOff
                )
            case "json", "jsonc":
                try mergeIntoJSONConfig(
                    at: configURL,
                    client: client,
                    binaryPath: binaryPath,
                    daemonURL: daemonURL,
                    directStdio: directStdio,
                    vaultOff: vaultOff
                )
            default:
                if client.id == "hermes" {
                    // Hermes' shared config.yaml: line-based block merge under
                    // `mcp_servers:` (schema source-grounded against the real
                    // hermes-agent example; parser-verified on macOS + Windows).
                    try mergeIntoHermesYAML(
                        at: configURL,
                        serverName: client.serverName,
                        binaryPath: binaryPath,
                        url: !directStdio && client.supportsLocalHTTP ? daemonURL : nil,
                        vaultOff: vaultOff
                    )
                } else {
                    // Unknown non-JSON, non-TOML config. Refuse loudly instead
                    // of writing JSON over a format we do not understand.
                    throw InstallerError.unsupportedConfigFormat(
                        format: configURL.pathExtension,
                        client: client.displayName,
                        path: configURL.path
                    )
                }
            }
        }
    }

    // MARK: - Continue YAML helper

    private static func installContinue(
        configURL: URL,
        binaryPath: String,
        httpURL: String?,
        vaultOff: Bool = false
    ) throws {
        let dir = configURL.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        // Continue expects a minimal YAML structure for each MCP server config.
        // HTTP-capable → streamable-http with a url (shares the resident daemon);
        // otherwise the stdio command entry. Only the required fields are written;
        // the format is stable per Continue docs.
        // Trailing newline: POSIX text hygiene.
        var yaml: String
        if let httpURL {
            yaml = "type: streamable-http\nurl: \(httpURL)\n"
        } else {
            yaml = "command: \(binaryPath)\nargs: [\"serve\"]\n"
            yaml += "env:\n  MOOTX01_HTTP_PORT: \"\"\n"
            if vaultOff {
                yaml += "  MOOTX01_VAULT: \"0\"\n"
            }
        }
        try yaml.write(to: configURL, atomically: true, encoding: .utf8)
    }
}
