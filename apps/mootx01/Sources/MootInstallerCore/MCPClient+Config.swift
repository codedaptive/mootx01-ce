// MCPClient+Config.swift
//
// MCP client registry: config location and format-aware wired detection. Overview: MCPClients.swift.

import Foundation

extension MCPClient {

    /// JSON servers key for this client. opencode's schema
    /// (https://opencode.ai/config.json) puts servers under top-level `mcp`;
    /// every other JSON client uses `mcpServers`.
    public var jsonServersKey: String {
        id == "opencode" ? "mcp" : "mcpServers"
    }

    /// Absolute config URL for this client on this machine. Static
    /// `configPath` resolution plus the two dynamic cases verified live:
    /// opencode prefers `opencode.jsonc` when present (a real install may
    /// carry only the .jsonc), and Hermes honors a `HERMES_HOME` env
    /// override before the platform default.
    public func resolvedConfigURL(homeDirectory: URL) -> URL {
        if id == "opencode" {
            let jsonc = homeDirectory.appendingPathComponent(
                ".config/opencode/opencode.jsonc", isDirectory: false)
            if FileManager.default.fileExists(atPath: jsonc.path) {
                return jsonc
            }
        }
        if id == "hermes",
           let hh = ProcessInfo.processInfo.environment["HERMES_HOME"]?
               .trimmingCharacters(in: .whitespaces),
           !hh.isEmpty {
            return URL(fileURLWithPath: hh).appendingPathComponent("config.yaml", isDirectory: false)
        }
        return homeDirectory.appendingPathComponent(configPath, isDirectory: false)
    }

    /// Whether this client's config currently carries the mootx01 entry.
    /// Format-aware: JSON looks for `<jsonServersKey>.<serverName>`, TOML
    /// for the `[mcp_servers.<serverName>]` table line, YAML for the
    /// 2-space-indented `<serverName>:` entry line (Hermes) or file
    /// existence (Continue's per-server file).
    public func wired(homeDirectory: URL) -> Bool {
        let configURL = resolvedConfigURL(homeDirectory: homeDirectory)
        guard FileManager.default.fileExists(atPath: configURL.path) else { return false }

        switch configURL.pathExtension.lowercased() {
        case "json", "jsonc":
            // Strip a possible leading UTF-8 BOM before parsing — a BOM'd config
            // would otherwise read as "not wired" and trigger a redundant re-wire.
            guard let data = (try? Data(contentsOf: configURL))?.strippingLeadingUTF8BOM,
                  let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                  let servers = obj[jsonServersKey] as? [String: Any] else { return false }
            return servers[serverName] != nil
        case "toml":
            guard let text = try? String(contentsOf: configURL, encoding: .utf8) else { return false }
            let header = "[mcp_servers.\(serverName)]"
            // CRLF configs leave a trailing \r after splitting on \n.
            return text.components(separatedBy: "\n")
                .contains { $0.trimmingCharacters(in: .whitespacesAndNewlines) == header }
        case "yaml", "yml":
            if id == "continue" { return true }  // per-server file: existence = wired
            guard let text = try? String(contentsOf: configURL, encoding: .utf8) else { return false }
            let entryHeader = "  \(serverName):"
            return text.components(separatedBy: "\n").contains { line in
                let t = line.hasSuffix(" ")
                    ? String(line.reversed().drop(while: { $0 == " " }).reversed())
                    : line
                return t == entryHeader
            }
        default:
            return false
        }
    }
}
