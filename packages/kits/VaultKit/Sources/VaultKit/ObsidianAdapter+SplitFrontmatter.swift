import Foundation

extension ObsidianAdapter {
    /// Split a raw file into (frontmatter map, body). When the file opens
    /// with a `---` fence, everything up to the next `---` line is parsed
    /// as flat `key: value` YAML; the body is everything after. With no
    /// opening fence the whole file is the body and the map is empty.
    static func splitFrontmatter(_ raw: String) -> ([String: String], String) {
        // Normalise only for fence detection; the body is reconstructed by
        // splitting into lines and rejoining, so content is logically
        // preserved but not a verbatim byte-range slice of the original.
        guard raw.hasPrefix("---\n") || raw.hasPrefix("---\r\n") else {
            return ([:], raw)
        }
        let lines = raw.components(separatedBy: "\n")
        // lines[0] is the opening "---". Find the closing fence.
        var closingIndex: Int? = nil
        for i in 1..<lines.count {
            let trimmed = lines[i].trimmingCharacters(in: CharacterSet(charactersIn: "\r"))
            if trimmed == "---" {
                closingIndex = i
                break
            }
        }
        guard let close = closingIndex else {
            // Unterminated fence — treat the whole file as body.
            return ([:], raw)
        }

        var map: [String: String] = [:]
        for i in 1..<close {
            let line = lines[i].trimmingCharacters(in: CharacterSet(charactersIn: "\r"))
            guard let colon = line.firstIndex(of: ":") else { continue }
            let key = String(line[line.startIndex..<colon]).trimmingCharacters(in: .whitespaces)
            let rawValue = String(line[line.index(after: colon)...]).trimmingCharacters(in: .whitespaces)
            guard !key.isEmpty else { continue }
            // Decode double-quoted YAML scalars produced by yamlScalarQuote.
            // A value that starts and ends with `"` is treated as a YAML
            // double-quoted scalar: the outer quotes are stripped and the
            // minimal escape sequences (\n, \r, \t, \\, \", \uXXXX) are
            // decoded so values round-trip verbatim through export→import.
            // Non-quoted values (no surrounding `"`) pass through unchanged.
            map[key] = ObsidianAdapter.decodeYamlDoubleQuoted(rawValue)
        }

        let bodyLines = lines[(close + 1)...]
        return (map, bodyLines.joined(separator: "\n"))
    }
}
