import Foundation

// BridgeConfig.swift — the bridge's JSON config schema and loader.
//
// The bridge is
// engine-agnostic: it talks to two MCP servers whose tool names it does not know
// in advance. The `verbMap` on each backend is the decoupling layer — it names
// which of THIS server's MCP tools mean write vs. query, plus the argument keys
// and constant write-context each one needs, so the bridge is never hardcoded to
// MemPalace's or mootx01's specific tool names.
//
//   - Two NAMED backends (`backendA`, `backendB`) plus `primary` naming which one
//     starts as primary.
//   - No list/fetch/pagination machinery: reads are forwarded verbatim to the
//     primary, and only classified writes are mirrored to the other backend.
//     A transfer-style full enumeration is out of scope for a live memory server.
//
// Config is JSON, decoded via Foundation Codable. JSON (not YAML) is deliberate:
// the Swift package adds no third-party dependency of its own, and Codable decodes JSON
// with no package; a YAML parser would need one.

/// Top-level bridge config: two named backends and which one starts as primary.
struct BridgeConfig: Codable, Sendable, Equatable {
    let backendA: BackendConfig
    let backendB: BackendConfig
    /// The `name` of the backend that starts as primary. Must equal
    /// `backendA.name` or `backendB.name`, else `ConfigError.unknownPrimary`.
    let primary: String

    private enum CodingKeys: String, CodingKey { case backendA, backendB, primary }

    init(backendA: BackendConfig, backendB: BackendConfig, primary: String) {
        self.backendA = backendA
        self.backendB = backendB
        self.primary = primary
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        self.backendA = try c.decode(BackendConfig.self, forKey: .backendA)
        self.backendB = try c.decode(BackendConfig.self, forKey: .backendB)
        guard let primary = try c.decodeIfPresent(String.self, forKey: .primary) else {
            throw ConfigError.missingField("primary")
        }
        // Validate at load time that `primary` names a real backend, so a typo
        // fails fast rather than silently defaulting at first read.
        guard primary == backendA.name || primary == backendB.name else {
            throw ConfigError.unknownPrimary(primary)
        }
        self.primary = primary
    }

    /// Decodes config.json. Throws ConfigError when a required verbMap entry is
    /// absent or `primary` names no backend — caught at load, not at first use.
    static func load(from url: URL) throws -> BridgeConfig {
        let data = try Data(contentsOf: url)
        return try JSONDecoder().decode(BridgeConfig.self, from: data)
    }
}
