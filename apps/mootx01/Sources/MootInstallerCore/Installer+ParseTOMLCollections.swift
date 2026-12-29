// Installer+ParseTOMLCollections.swift
//
// Parses TOML string arrays and inline string tables for the server-entry
// extraction.

import Foundation

extension Installer {
    /// Parse a TOML single-line array of strings (`["serve", "--db", "x"]`)
    /// via JSONSerialization — TOML inline string-array syntax is
    /// JSON-array-compatible. Any non-string element or
    /// parse failure returns nil (callers retain the entry).
    static func parseTOMLStringArray(_ raw: String) -> [String]? {
        let s = raw.trimmingCharacters(in: .whitespaces)
        guard s.hasPrefix("[") else { return nil }
        guard let close = indexOfClosingBracket(in: s, open: "[", close: "]") else { return nil }
        guard trailingIsCommentOrEmpty(String(s[s.index(after: close)...])) else { return nil }
        let body = String(s[...close])
        guard let data = body.data(using: .utf8),
              let arr = try? JSONSerialization.jsonObject(with: data) as? [Any]
        else { return nil }
        var strings: [String] = []
        for element in arr {
            guard let str = element as? String else { return nil }
            strings.append(str)
        }
        return strings
    }

    /// Parse a TOML inline table of string values
    /// (`{ MOOTX01_HTTP_PORT = "", MOOTX01_VAULT = "off" }`) into a map.
    /// Bare keys and string values only — anything else returns nil
    /// (callers retain the entry).
    static func parseTOMLInlineStringTable(_ raw: String) -> [String: Any]? {
        let s = raw.trimmingCharacters(in: .whitespaces)
        guard s.hasPrefix("{") else { return nil }
        guard let close = indexOfClosingBracket(in: s, open: "{", close: "}") else { return nil }
        guard trailingIsCommentOrEmpty(String(s[s.index(after: close)...])) else { return nil }
        let body = String(s[s.index(after: s.startIndex)..<close])
        guard let pairs = splitTopLevel(body, on: ",") else { return nil }
        var table: [String: Any] = [:]
        for pair in pairs {
            let trimmed = pair.trimmingCharacters(in: .whitespaces)
            if trimmed.isEmpty { continue }  // empty table, or trailing separator
            guard let eq = trimmed.firstIndex(of: "=") else { return nil }
            let key = trimmed[..<eq].trimmingCharacters(in: .whitespaces)
            let value = String(trimmed[trimmed.index(after: eq)...])
            guard !key.isEmpty, !key.hasPrefix("\""), !key.hasPrefix("'"),
                  let parsed = parseTOMLString(value)
            else { return nil }
            table[key] = parsed
        }
        return table
    }

    /// Index of the bracket closing the one `open` begins at, respecting
    /// TOML basic/literal string quoting so brackets inside values do not
    /// miscount. Returns nil when unbalanced.
    private static func indexOfClosingBracket(
        in s: String, open: Character, close: Character
    ) -> String.Index? {
        var depth = 0
        var inBasic = false, inLiteral = false, escaped = false
        var index = s.startIndex
        while index < s.endIndex {
            let c = s[index]
            if inBasic {
                if escaped { escaped = false }
                else if c == "\\" { escaped = true }
                else if c == "\"" { inBasic = false }
            } else if inLiteral {
                if c == "'" { inLiteral = false }
            } else {
                switch c {
                case "\"": inBasic = true
                case "'": inLiteral = true
                case open: depth += 1
                case close:
                    depth -= 1
                    if depth == 0 { return index }
                default: break
                }
            }
            index = s.index(after: index)
        }
        return nil
    }

    /// Split on `separator` occurrences outside TOML string quoting.
    /// Returns nil when quoting is unbalanced.
    private static func splitTopLevel(_ s: String, on separator: Character) -> [String]? {
        var parts: [String] = []
        var current = ""
        var inBasic = false, inLiteral = false, escaped = false
        for c in s {
            if inBasic {
                if escaped { escaped = false }
                else if c == "\\" { escaped = true }
                else if c == "\"" { inBasic = false }
                current.append(c)
            } else if inLiteral {
                if c == "'" { inLiteral = false }
                current.append(c)
            } else if c == separator {
                parts.append(current)
                current = ""
            } else {
                if c == "\"" { inBasic = true }
                else if c == "'" { inLiteral = true }
                current.append(c)
            }
        }
        guard !inBasic, !inLiteral else { return nil }
        parts.append(current)
        return parts
    }
}
