// Installer+ReplacingHermesBlock.swift
//
// Rewrites the `mcp_servers:` block of Hermes' config text.

import Foundation

extension Installer {
    /// Rewrite the `mcp_servers:` block: drop any existing `  <server>:`
    /// entry (with its more-indented children), then insert `replacement`
    /// immediately after the `mcp_servers:` line (creating the section at
    /// EOF when absent). `replacement: nil` = removal. Everything else
    /// preserved verbatim.
    static func replacingHermesBlock(
        in text: String,
        serverName: String,
        replacement: String?,
        path: String
    ) throws -> String {
        let lines = text.isEmpty ? [] : text.components(separatedBy: "\n")

        // Locate the top-level `mcp_servers:` line; refuse flow style.
        var sectionIdx: Int? = nil
        for (i, line) in lines.enumerated() {
            if line.hasPrefix("mcp_servers:") {
                let after = String(line.dropFirst("mcp_servers:".count))
                    .trimmingCharacters(in: .whitespaces)
                if !(after.isEmpty || after.hasPrefix("#")) {
                    throw InstallerError.malformedConfig(
                        path: path,
                        detail: "the 'mcp_servers' key uses YAML flow style; add the mootx01 entry manually."
                    )
                }
                sectionIdx = i
                break
            }
        }

        // Drop our existing entry (2-space key + >=4-space children),
        // tracking whether we are inside the mcp_servers section.
        let entryHeader = "  \(serverName):"
        var output: [String] = []
        var inSection = false
        var i = 0
        while i < lines.count {
            let line = lines[i]
            if let s = sectionIdx, i == s {
                inSection = true
            } else if inSection,
                      !line.trimmingCharacters(in: .whitespaces).isEmpty,
                      !line.hasPrefix(" "),
                      !line.hasPrefix("#") {
                inSection = false  // next top-level key ends the section
            }
            let trimmedEnd = line.hasSuffix(" ")
                ? String(line.reversed().drop(while: { $0 == " " }).reversed())
                : line
            if inSection, trimmedEnd == entryHeader {
                i += 1
                while i < lines.count {
                    let l = lines[i]
                    if l.hasPrefix("    "), !l.trimmingCharacters(in: .whitespaces).isEmpty {
                        i += 1  // child of our entry
                    } else {
                        break
                    }
                }
                continue
            }
            output.append(line)
            i += 1
        }

        if let block = replacement {
            if let pos = output.firstIndex(where: { $0.hasPrefix("mcp_servers:") }) {
                output.insert(block, at: pos + 1)
            } else {
                while let last = output.last,
                      last.trimmingCharacters(in: .whitespaces).isEmpty {
                    output.removeLast()
                }
                if !output.isEmpty { output.append("") }
                output.append("mcp_servers:")
                output.append(block)
            }
        }

        var result = output.joined(separator: "\n")
        if !result.hasSuffix("\n") { result += "\n" }
        return result
    }
}
