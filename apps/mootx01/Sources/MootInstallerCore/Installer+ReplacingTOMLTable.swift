// Installer+ReplacingTOMLTable.swift
//
// Replaces one TOML table, and its child subtables, in config text.

import Foundation

extension Installer {
    /// Return `text` with the TOML table named by `header` (and any of its child
    /// subtables) removed and `newTable` appended at the end.
    ///
    /// Line-based and order-insensitive: TOML table order is not significant, so
    /// re-appending the server table at the end is valid as long as all
    /// preserved top-level keys precede it (they always do — top-level keys are
    /// only legal before the first table header). A child subtable is any header
    /// beginning `"[mcp_servers.<serverName>."`; those are consumed with the
    /// parent so a re-install never leaves an orphaned subtable behind.
    static func replacingTOMLTable(in text: String, header: String, with newTable: String) -> String {
        // header is "[mcp_servers.mootx01]"; childPrefix is "[mcp_servers.mootx01."
        let childPrefix = String(header.dropLast()) + "."
        // CRLF is one Swift Character, so split on the LF substring, not a Character.
        // Match Rust's trim() for comparisons while preserving raw CRs in output.
        let lines = text.isEmpty ? [] : text.components(separatedBy: "\n")
        var output: [String] = []
        var i = 0
        while i < lines.count {
            let trimmed = lines[i].trimmingCharacters(in: .whitespacesAndNewlines)
            if trimmed == header || trimmed.hasPrefix(childPrefix) {
                // Skip this table's header and body up to (not including) the next
                // unrelated table header or EOF. Other mootx01 child subtables
                // encountered mid-skip are consumed too.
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
        // Drop trailing blank lines (including CR-only lines) from the preserved
        // content so the appended table is separated by exactly one blank line.
        while let last = output.last, last.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            output.removeLast()
        }
        var result = output.joined(separator: "\n")
        if !result.isEmpty { result += "\n\n" }
        result += newTable + "\n"
        return result
    }
}
