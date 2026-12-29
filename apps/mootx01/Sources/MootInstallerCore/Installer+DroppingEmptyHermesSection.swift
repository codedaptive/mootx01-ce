// Installer+DroppingEmptyHermesSection.swift
//
// Drops an empty `mcp_servers:` section from Hermes' config text.

import Foundation

extension Installer {
    /// Drop a `mcp_servers:` line whose section body is empty (blank lines
    /// only up to the next top-level key or EOF), plus one preceding blank
    /// separator. A section retaining any content — entries or comments —
    /// is left untouched.
    static func droppingEmptyHermesSection(_ text: String) -> String {
        let lines = text.components(separatedBy: "\n")
        guard let idx = lines.firstIndex(where: { line in
            guard line.hasPrefix("mcp_servers:") else { return false }
            let after = String(line.dropFirst("mcp_servers:".count))
                .trimmingCharacters(in: .whitespaces)
            return after.isEmpty || after.hasPrefix("#")
        }) else { return text }

        var end = idx + 1
        while end < lines.count {
            let l = lines[end]
            let blank = l.trimmingCharacters(in: .whitespaces).isEmpty
            if !blank, !l.hasPrefix(" ") { break }      // next top-level key
            if !blank { return text }                    // section still has content
            end += 1
        }
        var output = Array(lines[..<idx])
        if let last = output.last, last.trimmingCharacters(in: .whitespaces).isEmpty,
           output.count >= 2,
           !output[output.count - 2].trimmingCharacters(in: .whitespaces).isEmpty {
            output.removeLast()  // collapse the single blank separator we added
        }
        output.append(contentsOf: lines[end...])
        var result = output.joined(separator: "\n")
        if !result.hasSuffix("\n") { result += "\n" }
        return result
    }
}
