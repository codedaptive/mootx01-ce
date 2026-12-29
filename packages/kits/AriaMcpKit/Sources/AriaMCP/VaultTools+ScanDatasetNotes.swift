// VaultTools+ScanDatasetNotes.swift
// The vault scan for dataset handle notes and its frontmatter readers.

import Foundation

extension VaultTools {

    /// Parse a Markdown note's YAML frontmatter block into a string dictionary.
    ///
    /// Handles BOM prefix. Strips surrounding double-quotes from string values.
    /// Returns an empty dict when no frontmatter block is found.
    private static func parseFrontmatter(_ content: String) -> [String: String] {
        let s = content.hasPrefix("\u{FEFF}") ? String(content.dropFirst()) : content
        guard s.hasPrefix("---") else { return [:] }
        var result: [String: String] = [:]
        let lines = s.components(separatedBy: "\n")
        var i = 1
        while i < lines.count {
            let line = lines[i]
            if line.trimmingCharacters(in: .whitespaces).hasPrefix("---") { break }
            if let colonIdx = line.firstIndex(of: ":") {
                let key = String(line[line.startIndex..<colonIdx])
                    .trimmingCharacters(in: .whitespaces)
                var val = String(line[line.index(after: colonIdx)...])
                    .trimmingCharacters(in: .whitespaces)
                // Strip surrounding double-quotes (YAML bare-string quoting convention).
                if val.count >= 2 && val.hasPrefix("\"") && val.hasSuffix("\"") {
                    val = String(val.dropFirst().dropLast())
                }
                if !key.isEmpty { result[key] = val }
            }
            i += 1
        }
        return result
    }

    /// Extract the body of a Markdown note — the text after the closing `---` block.
    private static func extractMdBody(_ content: String) -> String {
        let s = content.hasPrefix("\u{FEFF}") ? String(content.dropFirst()) : content
        guard s.hasPrefix("---") else { return s }
        let lines = s.components(separatedBy: "\n")
        var i = 1
        while i < lines.count {
            if lines[i].trimmingCharacters(in: .whitespaces).hasPrefix("---") {
                let tail = lines[(i + 1)...]
                return tail.joined(separator: "\n")
                    .trimmingCharacters(in: .whitespacesAndNewlines)
            }
            i += 1
        }
        return ""
    }

    /// Scan the vault for dataset handle notes (contentKind: 7 in frontmatter).
    ///
    /// Mirrors `ObsidianAdapter.toIR`: skips hidden directories and OKF nav files.
    /// Returns an empty array on any filesystem error (non-fatal caller contract).
    static func scanDatasetNotes(vaultURL: URL) -> [VaultDatasetNoteRecord] {
        var results: [VaultDatasetNoteRecord] = []
        let fm = FileManager.default
        guard let enumerator = fm.enumerator(
            at: vaultURL,
            includingPropertiesForKeys: [.isRegularFileKey],
            options: [.skipsHiddenFiles]
        ) else { return [] }
        for case let fileURL as URL in enumerator where fileURL.pathExtension == "md" {
            guard let rv = try? fileURL.resourceValues(forKeys: [.isRegularFileKey]),
                  rv.isRegularFile == true else { continue }
            // Navigation files are not notes (mirrors hashAllNotes).
            if isOKFNavigationFileName(fileURL.lastPathComponent) { continue }
            guard let data = try? Data(contentsOf: fileURL),
                  let content = String(data: data, encoding: .utf8) else { continue }
            let fm_ = parseFrontmatter(content)
            // contentKind 7 → ContentKind.dataset (LocusKit/Sources/Drawers/ContentKind.swift).
            guard fm_["contentKind"] == "7" else { continue }
            results.append(VaultDatasetNoteRecord(
                path: relativePath(of: fileURL, under: vaultURL),
                frontmatter: fm_,
                body: extractMdBody(content)))
        }
        return results
    }
}
