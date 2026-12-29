// HarnessMemoryCLAUDE.swift
//
// Harness Memory Mode: the CLAUDE.md sentinel block. Overview: HarnessMemoryPaths.swift.

import Foundation

/// Pure functions for merging and removing the memory-governance block from
/// `~/.claude/CLAUDE.md`. The block is delimited by sentinel HTML comments
/// so disable removes exactly our content and nothing else.
public enum HarnessMemoryCLAUDE {

    // Sentinel markers — HTML comments that are visible to language models but
    // do not render in Markdown previews. These are the removal key for disable.
    static let beginMarker = "<!-- mootx01:harness-memory:begin -->"
    static let endMarker   = "<!-- mootx01:harness-memory:end -->"

    /// The block content injected into CLAUDE.md.
    /// Uses explicit variable interpolation to ensure the markers are canonical.
    static var block: String {
        """

        \(beginMarker)
        # Memory Governance — MOOTx01 Harness Memory Mode

        File memories with `moot_file_memory` (location: `harness/<project>/<name>`) and recall
        them with `moot_memory_search` / `moot_recall_*`. Do NOT write markdown files to
        `~/.claude/projects/*/memory/` — those writes are intercepted and routed to the estate.

        The estate provides semantic recall, temporal grading, contradiction hunting, and
        cross-session linking that the flat project-memory directory never had.
        \(endMarker)
        """
    }

    // MARK: - Pure string transforms

    /// Returns true if our sentinel block is already present in `content`.
    public static func hasBlock(in content: String) -> Bool {
        content.contains(beginMarker)
    }

    /// Return `content` with our sentinel block appended.
    /// Idempotent: if the block is already present, returns `content` unchanged.
    public static func mergeBlock(into content: String) -> String {
        guard !hasBlock(in: content) else { return content }
        return content + block
    }

    /// Return `content` with our sentinel block removed.
    /// Removes from the newline before `beginMarker` through to the line
    /// containing `endMarker` (inclusive). If the block is absent, returns
    /// `content` unchanged.
    public static func removeBlock(from content: String) -> String {
        guard hasBlock(in: content),
              let beginRange = content.range(of: beginMarker),
              let endRange = content.range(of: endMarker) else {
            return content
        }

        // Extend begin backward to include the leading newline (part of `block`).
        var removeStart = beginRange.lowerBound
        if removeStart > content.startIndex {
            let prev = content.index(before: removeStart)
            if content[prev].isNewline {
                removeStart = prev
            }
        }

        // Extend end forward past the trailing newline, if any.
        var removeEnd = endRange.upperBound
        if removeEnd < content.endIndex, content[removeEnd].isNewline {
            removeEnd = content.index(after: removeEnd)
        }

        var result = content
        result.removeSubrange(removeStart..<removeEnd)
        return result
    }

    // MARK: - File I/O

    /// Merge block into the CLAUDE.md at `url`, creating the file and its
    /// parent directory if absent. No-op if block is already present.
    public static func enable(at url: URL) throws {
        let existing: String
        if FileManager.default.fileExists(atPath: url.path) {
            existing = try String(contentsOf: url, encoding: .utf8)
        } else {
            existing = ""
            try FileManager.default.createDirectory(
                at: url.deletingLastPathComponent(),
                withIntermediateDirectories: true
            )
        }
        let updated = mergeBlock(into: existing)
        guard updated != existing else { return }
        try updated.write(to: url, atomically: true, encoding: .utf8)
    }

    /// Remove our sentinel block from the CLAUDE.md at `url`.
    /// No-op if the file is absent or the block is not present.
    public static func disable(at url: URL) throws {
        guard FileManager.default.fileExists(atPath: url.path) else { return }
        let existing = try String(contentsOf: url, encoding: .utf8)
        let updated = removeBlock(from: existing)
        guard updated != existing else { return }
        try updated.write(to: url, atomically: true, encoding: .utf8)
    }
}
