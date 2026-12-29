// DatasetTools+CSVRecordParsing.swift
// CSV line splitting and record parsing.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

extension DatasetTools {

    // MARK: - CSV record parsing

    /// Split CSV content into non-empty logical lines.
    ///
    /// CRLF and a lone CR each end a line, decided per scalar, as does LF.
    /// Lines are kept untrimmed; non-blank interior lines carry row data. A line
    /// is dropped only when every scalar in it is Unicode White_Space.
    static func splitCSVLines(_ content: String) -> [String] {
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

    /// Parse one CSV record (line) into an array of field strings.
    ///
    /// Handles RFC-4180 quoting: a field wrapped in double-quotes may contain
    /// commas, newlines, and escaped double-quotes (two consecutive double-quotes
    /// represent one literal double-quote).
    ///
    /// Walks the record per scalar, so a delimiter followed by a combining mark
    /// still delimits. Each field is trimmed of Unicode White_Space after quote
    /// handling, which is Rust's `str::trim`; a quoted field's leading and
    /// trailing whitespace is trimmed too.
    static func parseCSVRecord(_ line: String) -> [String] {
        var fields: [String] = []
        var current = String.UnicodeScalarView()
        var inQuotes = false
        let units = Array(line.unicodeScalars)
        var i = 0
        while i < units.count {
            let u = units[i]
            if inQuotes {
                if u == "\"" {
                    // Double double-quote → one literal double-quote.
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
}
