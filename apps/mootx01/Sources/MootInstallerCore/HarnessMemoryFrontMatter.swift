// HarnessMemoryFrontMatter.swift
//
// Harness Memory Mode: front matter metadata line carrier. Overview: HarnessMemoryPaths.swift.

import Foundation

/// Byte-exact front matter carrier for one `<key>: <value>` line under the
/// YAML `metadata:` mapping of a file on disk.
///
/// Two keys ride on it. Restore writes each file with a `moot_memory_id` line
/// so a later re-enable can match the file to its row without listing
/// superseded rows (the server never returns them). Restore marks the
/// `MEMORY.md` index it generates with `moot_generated_index: true` so a later
/// re-enable discards that index instead of filing it as a memory. Three
/// cases, line-based, `\n` only, no regex and no YAML parser:
///   1. Block present with a `metadata:` line: the key line goes directly
///      after `metadata:` (Claude Code memory files have this shape).
///   2. Block present without `metadata:`: `metadata:` plus the key line go
///      directly before the closing fence.
///   3. No block (MEMORY.md): a block of four lines is prepended, two fences
///      around `metadata:` and the key line.
/// `strip` is the exact byte inverse of `inject` for the same key. A shared
/// test vector pins the exact bytes.
public enum HarnessMemoryFrontMatter {

    /// The front matter key that carries the estate memory id.
    public static let key = "moot_memory_id"

    /// The front matter key that marks a `MEMORY.md` index written by restore.
    /// Its value is always `true`; ingest removes such a file without filing it.
    public static let generatedIndexKey = "moot_generated_index"

    private static let fenceLine = "---\n"
    private static let fence = "---"
    private static let metadataLine = "metadata:"

    /// A carried line is a child of `metadata:`, so it carries the two-space indent.
    private static func linePrefix(for key: String) -> String {
        "  \(key): "
    }

    /// Return `content` with `moot_memory_id: <memoryId>` under `metadata:`.
    /// Thin wrapper over `inject(_:key:value:)` for the memory id key.
    public static func inject(_ content: String, memoryId: String) -> String {
        inject(content, key: key, value: memoryId)
    }

    /// Split `content` into its `moot_memory_id` (if any) and the remaining body.
    /// Thin wrapper over `strip(_:key:)` for the memory id key.
    public static func strip(_ content: String) -> (memoryId: String?, body: String) {
        let (value, body) = strip(content, key: key)
        return (value, body)
    }

    /// Return `content` with `<key>: <value>` under `metadata:`.
    ///
    /// When `content` opens a front matter block (`---\n` first, and a later
    /// line that is exactly `---`), the key line is inserted after an existing
    /// `metadata:` line, or `metadata:` and the key line are inserted before the
    /// closing fence. Otherwise a new block holding only `metadata:` and the
    /// key line is prepended. Every other byte of `content` is preserved.
    public static func inject(_ content: String, key: String, value: String) -> String {
        let keyLine = linePrefix(for: key) + value
        guard let (blockStart, closingStart) = blockBounds(of: content) else {
            return fenceLine + metadataLine + "\n" + keyLine + "\n" + fenceLine + content
        }
        var lines = blockLines(content[blockStart..<closingStart])
        if let index = lines.firstIndex(of: metadataLine) {
            lines.insert(keyLine, at: index + 1)
        } else {
            lines.append(metadataLine)
            lines.append(keyLine)
        }
        return fenceLine + joined(lines) + content[closingStart...]
    }

    /// Split `content` into the value of `<key>` (if any) and the remaining body.
    ///
    /// The first `  <key>: <value>` line inside a leading front matter block is
    /// removed. A `metadata:` line directly above it is removed too when
    /// nothing indented follows it any more. When the block is then empty both
    /// fence lines are removed. The body is byte-identical to `content` apart
    /// from those removals. Without the key line the result is `(nil, content)`.
    public static func strip(_ content: String, key: String) -> (value: String?, body: String) {
        let prefix = linePrefix(for: key)
        guard let (blockStart, closingStart) = blockBounds(of: content) else {
            return (nil, content)
        }
        var lines = blockLines(content[blockStart..<closingStart])
        guard let index = lines.firstIndex(where: { $0.hasPrefix(prefix) }) else {
            return (nil, content)
        }
        let value = lines[index].dropFirst(prefix.count)
            .trimmingCharacters(in: .whitespaces)
        lines.remove(at: index)
        if index > 0, lines[index - 1] == metadataLine {
            // `metadata:` stays only while it still has an indented child.
            let childFollows = index < lines.count && lines[index].hasPrefix("  ")
            if !childFollows { lines.remove(at: index - 1) }
        }
        if lines.isEmpty {
            // Block held only our lines: drop both fence lines.
            var bodyStart = content.index(closingStart, offsetBy: fence.count)
            if bodyStart < content.endIndex, content[bodyStart] == "\n" {
                bodyStart = content.index(after: bodyStart)
            }
            return (value, String(content[bodyStart...]))
        }
        return (value, fenceLine + joined(lines) + content[closingStart...])
    }

    // MARK: - Private helpers

    /// `(blockStart, closingStart)` when `content` opens with `---\n` and a
    /// later line is exactly `---`. `blockStart` is the index after the opening
    /// fence line; `closingStart` is the index of the closing fence line.
    private static func blockBounds(of content: String) -> (String.Index, String.Index)? {
        guard content.hasPrefix(fenceLine) else { return nil }
        let blockStart = content.index(content.startIndex, offsetBy: fenceLine.count)
        var lineStart = blockStart
        while lineStart < content.endIndex {
            let lineEnd = content[lineStart...].firstIndex(of: "\n") ?? content.endIndex
            if content[lineStart..<lineEnd] == fence { return (blockStart, lineStart) }
            guard lineEnd < content.endIndex else { break }
            lineStart = content.index(after: lineEnd)
        }
        return nil
    }

    /// The block's lines without their newlines. The block always ends with a
    /// newline (the closing fence starts a line), so the trailing empty piece
    /// from the split is dropped.
    private static func blockLines(_ block: Substring) -> [String] {
        guard !block.isEmpty else { return [] }
        var lines = block.split(separator: "\n", omittingEmptySubsequences: false).map(String.init)
        lines.removeLast()
        return lines
    }

    /// Inverse of `blockLines`: every line followed by its newline.
    private static func joined(_ lines: [String]) -> String {
        lines.map { $0 + "\n" }.joined()
    }
}
