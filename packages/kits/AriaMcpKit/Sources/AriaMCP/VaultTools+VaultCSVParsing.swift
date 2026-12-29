// VaultTools+VaultCSVParsing.swift
// Vault CSV line splitting, record parsing and cell typing for dataset import.

import Foundation
import PersistenceKit

extension VaultTools {

    // MARK: - Vault CSV parsing (copies of DatasetTools helpers)
    //
    // VaultTools keeps its own copies of the CSV line splitter and record parser
    // rather than calling DatasetTools.splitCSVLines and DatasetTools.parseCSVRecord.
    // The logic must stay identical; a change to one must mirror the other.

    /// Split vault CSV content into non-empty logical lines.
    ///
    /// CRLF and a lone CR each end a line, decided per scalar, as does LF.
    /// Lines are kept untrimmed. A line is dropped only when every scalar in it
    /// is Unicode White_Space.
    static func vaultSplitCSVLines(_ content: String) -> [String] {
        var lines: [String] = []
        var line = String.UnicodeScalarView()
        let units = Array(content.unicodeScalars)
        var i = 0
        while i < units.count {
            let u = units[i]
            i += 1
            if u == "\r" {
                if i < units.count && units[i] == "\n" { i += 1 }
                lines.append(String(line))
                line = String.UnicodeScalarView()
            } else if u == "\n" {
                lines.append(String(line))
                line = String.UnicodeScalarView()
            } else {
                line.append(u)
            }
        }
        lines.append(String(line))
        return lines.filter { text in
            !text.unicodeScalars.allSatisfy { $0.properties.isWhitespace }
        }
    }

    /// Parse one RFC-4180 CSV record into field strings.
    ///
    /// Walks the record per scalar, so a delimiter followed by a combining mark
    /// still delimits. Each field is trimmed of Unicode White_Space after quote
    /// handling, which is Rust's `str::trim`; a quoted field's leading and
    /// trailing whitespace is trimmed too.
    static func vaultParseCSVRecord(_ line: String) -> [String] {
        var fields: [String] = []
        var current = String.UnicodeScalarView()
        var inQuotes = false
        let units = Array(line.unicodeScalars)
        var i = 0
        while i < units.count {
            let u = units[i]
            if inQuotes {
                if u == "\"" {
                    if i + 1 < units.count && units[i + 1] == "\"" {
                        current.append("\""); i += 2
                    } else {
                        inQuotes = false; i += 1
                    }
                } else {
                    current.append(u); i += 1
                }
            } else if u == "\"" {
                inQuotes = true; i += 1
            } else if u == "," {
                fields.append(ScalarText.trimmingWhitespace(String(current)))
                current = String.UnicodeScalarView(); i += 1
            } else {
                current.append(u); i += 1
            }
        }
        fields.append(ScalarText.trimmingWhitespace(String(current)))
        return fields
    }

    /// Convert a raw string cell to TypedValue; nil or an empty string becomes null.
    /// For a nonempty FLOAT cell, only finite parses become FLOAT; otherwise the exact
    /// parsed-cell text is kept because datasets cannot store a nonfinite FLOAT.
    static func vaultParseTypedValue(_ raw: String?, as type_: ColumnType) -> TypedValue {
        guard let s = raw, !s.isEmpty else { return .null }
        switch type_ {
        case .int:
            return Int64(s).map { .int($0) } ?? .text(s)
        case .float:
            guard let value = Double(s), value.isFinite else { return .text(s) }
            return .float(value)
        case .bool:
            switch s.lowercased() {
            case "true", "1", "yes": return .bool(true)
            case "false", "0", "no": return .bool(false)
            default: return .text(s)
            }
        case .text:
            return .text(s)
        default:
            return .text(s)
        }
    }
}
