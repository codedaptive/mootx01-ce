// DepthInstaller+RewriteBareMootCommand.swift
//
// Rewrites the bare `mootx01` command placeholder to the placed binary.

import Foundation

extension DepthInstaller {
    /// As of the current platform matrix,
    /// this rewrite is DEAD for every host `installPlugin` can reach.
    /// `installPlugin` only runs for `family == "manifestBundle"` hosts
    /// (`host.supportsPlugin`) — antigravity, claude-code, codex, cursor,
    /// gemini-cli, github-copilot — and every one of those packages an
    /// HTTP-shaped entry (`httpTyped`/`http`/`httpServerUrl`; plugin-owned MCP connections),
    /// which carries no `command` field at all. Xcode is the one host whose
    /// package still uses the proxy-bridge `command`/`args` shape, but Xcode
    /// is `family == "ideConfig"` — `supportsPlugin` is false for it, so it
    /// never reaches `installPlugin` (it ceils at Mode 2/skills instead; see
    /// `apply`'s `.plugin` branch). moduleCode hosts (cline, hermes,
    /// opencode) are in the same position — no plugin package is
    /// materialized for them at all.
    ///
    /// This function is kept, not deleted, as forward-compatible dead code:
    /// if the packager's platform matrix ever promotes a host to
    /// `manifestBundle` before its HTTP transport is verified (matching
    /// today's Xcode disposition), or a currently-HTTP host's schema turns
    /// out not to support HTTP after all and falls back to the proxy
    /// bridge, its embedded package would carry the portable bare
    /// executable name `"mootx01"` that must become the placed binary's
    /// absolute path at install time — exactly what this function does.
    // Internal (not private), matching `injectVaultEnv`'s access level —
    // both are direct-unit-test targets from `MootInstallerCoreTests` via
    // `@testable import`.
    static func rewriteBareMootCommand(in contents: String, binaryPath: String) -> String {
        let escapedBinaryPath = jsonEscapedString(binaryPath)
        return contents
            .replacingOccurrences(of: "\"command\" : \"mootx01\"", with: "\"command\" : \"\(escapedBinaryPath)\"")
            .replacingOccurrences(of: "\"command\": \"mootx01\"", with: "\"command\": \"\(escapedBinaryPath)\"")
    }

    private static func jsonEscapedString(_ value: String) -> String {
        // Use .withoutEscapingSlashes so paths like /usr/local/bin/mootx01 are
        // written verbatim in the rewritten MCP config. Forward slashes are legal
        // unescaped in JSON (RFC 8259 §7); escaping them as \/ adds noise without
        // benefit and breaks string-search assertions in both tests and shell scripts.
        // .withoutEscapingSlashes is available on macOS 13+ (target is macOS 15+).
        let encoder = JSONEncoder()
        encoder.outputFormatting = .withoutEscapingSlashes
        guard let data = try? encoder.encode(value),
              let encoded = String(data: data, encoding: .utf8),
              encoded.count >= 2
        else {
            return value.replacingOccurrences(of: "\\", with: "\\\\")
                .replacingOccurrences(of: "\"", with: "\\\"")
        }
        return String(encoded.dropFirst().dropLast())
    }
}
