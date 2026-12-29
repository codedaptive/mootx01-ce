// Installer+ParseTOMLString.swift
//
// Parses one TOML string value for the server-entry extraction.

import Foundation

extension Installer {
    /// Parse a TOML basic (`"…"`) or literal (`'…'`) string value,
    /// tolerating a trailing `# comment`. Returns nil for anything else
    /// (multi-line strings, bare values, malformed quoting). Basic-string
    /// escapes are decoded via JSONSerialization — TOML basic-string escape
    /// syntax is JSON-compatible for the single-line shapes written here.
    static func parseTOMLString(_ raw: String) -> String? {
        let s = raw.trimmingCharacters(in: .whitespaces)
        guard let first = s.first else { return nil }
        if first == "\"" {
            var index = s.index(after: s.startIndex)
            var escaped = false
            while index < s.endIndex {
                let c = s[index]
                if escaped {
                    escaped = false
                } else if c == "\\" {
                    escaped = true
                } else if c == "\"" {
                    guard trailingIsCommentOrEmpty(String(s[s.index(after: index)...]))
                    else { return nil }
                    let slice = String(s[...index])
                    guard let data = "[\(slice)]".data(using: .utf8),
                          let arr = try? JSONSerialization.jsonObject(with: data) as? [String],
                          arr.count == 1
                    else { return nil }
                    return arr[0]
                }
                index = s.index(after: index)
            }
            return nil
        }
        if first == "'" {
            // Literal string: no escapes, verbatim to the next single quote.
            let afterOpen = s.index(after: s.startIndex)
            guard let close = s[afterOpen...].firstIndex(of: "'") else { return nil }
            guard trailingIsCommentOrEmpty(String(s[s.index(after: close)...]))
            else { return nil }
            return String(s[afterOpen..<close])
        }
        return nil
    }

    /// True when what follows a parsed value is nothing, whitespace, or a
    /// `# comment` — the only things TOML allows after a value on one line.
    static func trailingIsCommentOrEmpty(_ rest: String) -> Bool {
        let t = rest.trimmingCharacters(in: .whitespaces)
        return t.isEmpty || t.hasPrefix("#")
    }
}
