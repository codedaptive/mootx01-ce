// CodexNativeMemorySettings.swift
//
// Codex-native memory: the narrow config.toml editor.

import Foundation

/// Narrow TOML editor for the three documented Codex memory settings. It
/// preserves comments, ordering, unrelated keys, and unrelated tables.
public enum CodexNativeMemorySettings {
    public static let managedKeys = [
        "features.memories",
        "memories.generate_memories",
        "memories.use_memories",
    ]

    public static func snapshot(in text: String) -> [String: CodexPriorSetting] {
        Dictionary(uniqueKeysWithValues: managedKeys.map { dotted in
            let parts = dotted.split(separator: ".", maxSplits: 1).map(String.init)
            let raw = value(in: text, table: parts[0], key: parts[1])
            return (dotted, CodexPriorSetting(existed: raw != nil, rawValue: raw))
        })
    }

    public static func disableNativeMemories(in text: String) -> String {
        var result = text
        result = setting(in: result, table: "features", key: "memories", rawValue: "false")
        result = setting(in: result, table: "memories", key: "generate_memories", rawValue: "false")
        result = setting(in: result, table: "memories", key: "use_memories", rawValue: "false")
        return result
    }

    public static func restore(_ snapshot: [String: CodexPriorSetting], in text: String) -> String {
        var result = text
        for dotted in managedKeys {
            guard let prior = snapshot[dotted] else { continue }
            let parts = dotted.split(separator: ".", maxSplits: 1).map(String.init)
            result = setting(
                in: result, table: parts[0], key: parts[1],
                rawValue: prior.existed ? prior.rawValue : nil)
        }
        return result
    }

    /// Returns the raw right-hand side of `key` inside `[table]` in a Codex
    /// `config.toml` text, trimmed of surrounding whitespace, or nil when the
    /// table or key is absent. Comment lines are skipped. A CRLF config reads
    /// the same as LF: the CR byte is stripped from headers, keys and values.
    public static func value(in text: String, table: String, key: String) -> String? {
        // String.split treats CRLF as one Character; components splits at LF so
        // trimming newlines also removes the retained CR from headers and values.
        let lines = text.components(separatedBy: "\n")
        var activeTable: String?
        for line in lines {
            let trimmed = line.trimmingCharacters(in: .whitespacesAndNewlines)
            if trimmed.hasPrefix("[") && trimmed.hasSuffix("]") {
                activeTable = String(trimmed.dropFirst().dropLast())
                continue
            }
            guard activeTable == table, !trimmed.hasPrefix("#"),
                  let equal = trimmed.firstIndex(of: "=") else { continue }
            let lhs = trimmed[..<equal].trimmingCharacters(in: .whitespacesAndNewlines)
            if lhs == key {
                return String(trimmed[trimmed.index(after: equal)...])
                    .trimmingCharacters(in: .whitespacesAndNewlines)
            }
        }
        return nil
    }

    static func setting(in text: String, table: String, key: String, rawValue: String?) -> String {
        // String.split treats CRLF as one Character; split at LF with components
        // and trim only for matching. Untouched lines keep their CR bytes
        // verbatim, except that an appended table first collapses the trailing
        // blank run (CR-only lines included) to one LF separator line.
        var lines = text.components(separatedBy: "\n")
        if lines.last == "" { lines.removeLast() }
        var tableStart: Int?
        var tableEnd = lines.count
        for (index, line) in lines.enumerated() {
            let trimmed = line.trimmingCharacters(in: .whitespacesAndNewlines)
            guard trimmed.hasPrefix("[") && trimmed.hasSuffix("]") else { continue }
            let name = String(trimmed.dropFirst().dropLast())
            if name == table { tableStart = index; continue }
            if tableStart != nil { tableEnd = index; break }
        }

        if let start = tableStart {
            var found: Int?
            if start + 1 < tableEnd {
                for index in (start + 1)..<tableEnd {
                    let trimmed = lines[index].trimmingCharacters(in: .whitespacesAndNewlines)
                    guard !trimmed.hasPrefix("#"), let equal = trimmed.firstIndex(of: "=") else { continue }
                    if trimmed[..<equal].trimmingCharacters(in: .whitespacesAndNewlines) == key {
                        found = index
                        break
                    }
                }
            }
            if let found {
                if let rawValue {
                    // Replacements retain their line ending; inserted lines use LF.
                    let suffix = lines[found].hasSuffix("\r") ? "\r" : ""
                    lines[found] = "\(key) = \(rawValue)\(suffix)"
                } else { lines.remove(at: found) }
            } else if let rawValue {
                lines.insert("\(key) = \(rawValue)", at: tableEnd)
            }
        } else if let rawValue {
            // Drop the trailing blank run, whitespace-only and CR-only lines
            // included, then separate the appended table with one LF blank line.
            while lines.last?.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty == true { lines.removeLast() }
            if !lines.isEmpty { lines.append("") }
            lines.append("[\(table)]")
            lines.append("\(key) = \(rawValue)")
        }
        return lines.joined(separator: "\n") + "\n"
    }
}
