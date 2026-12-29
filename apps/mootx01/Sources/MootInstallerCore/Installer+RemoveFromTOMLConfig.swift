// Installer+RemoveFromTOMLConfig.swift
//
// Removes the mootx01 table from a TOML client config.

import Foundation

extension Installer {
    /// Remove the `[mcp_servers.<serverName>]` table (and child subtables)
    /// from a TOML config. Mirrors the install-side skip logic, then trims
    /// trailing blank runs to a single trailing newline — so an
    /// install → uninstall pair restores the original file byte-identically
    /// (the install appended exactly one blank separator + our table).
    public static func removeFromTOMLConfig(at configURL: URL, serverName: String) throws {
        guard FileManager.default.fileExists(atPath: configURL.path) else { return }
        let text = try String(contentsOf: configURL, encoding: .utf8)
        let header = "[mcp_servers.\(serverName)]"
        let childPrefix = String(header.dropLast()) + "."
        // CRLF is one Swift Character, so split on the LF substring, not a Character.
        // Match Rust's trim() for comparisons while preserving raw CRs in output.
        let lines = text.isEmpty ? [] : text.components(separatedBy: "\n")
        var output: [String] = []
        var i = 0
        var removed = false
        while i < lines.count {
            let trimmed = lines[i].trimmingCharacters(in: .whitespacesAndNewlines)
            if trimmed == header || trimmed.hasPrefix(childPrefix) {
                removed = true
                i += 1
                while i < lines.count {
                    let t = lines[i].trimmingCharacters(in: .whitespacesAndNewlines)
                    if t.hasPrefix("[") && t != header && !t.hasPrefix(childPrefix) { break }
                    i += 1
                }
                continue
            }
            output.append(lines[i])
            i += 1
        }
        guard removed else { return }
        // Rust's trim() also treats a preserved CR-only line as a trailing blank.
        while let last = output.last, last.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            output.removeLast()
        }
        var result = output.joined(separator: "\n")
        if !result.isEmpty { result += "\n" }
        try result.write(to: configURL, atomically: true, encoding: .utf8)
    }
}
