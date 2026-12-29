// MCPServerEntryBuilder.swift
//
// MCP client registry: the legacy stdio entry builder. Overview: MCPClients.swift.

import Foundation

public enum MCPServerEntryBuilder {

    /// Build the legacy stdio entry. Referenced only by tests; the production
    /// installer dispatches per-client shapes through `Installer.install`.
    public static func entry(binaryPath: String) -> MCPServerEntry {
        MCPServerEntry(command: binaryPath, args: [], env: [:])
    }

    /// Serialize the entry as compact JSON. Sorted keys keep the output stable
    /// across runs and friendly for diff review.
    public static func entryJSON(binaryPath: String) throws -> String {
        let encoder = JSONEncoder()
        // .withoutEscapingSlashes keeps absolute paths human-readable
        // in diffs (no "\/" in the rendered JSON). Sorted-keys keeps
        // the output stable across runs.
        encoder.outputFormatting = [.sortedKeys, .withoutEscapingSlashes]
        let data = try encoder.encode(entry(binaryPath: binaryPath))
        return String(decoding: data, as: UTF8.self)
    }
}
