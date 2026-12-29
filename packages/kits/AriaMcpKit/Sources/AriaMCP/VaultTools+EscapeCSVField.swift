// VaultTools+EscapeCSVField.swift
// RFC-4180 field escaping for companion CSV export.

import Foundation

extension VaultTools {

    /// RFC-4180 CSV field escaping: wraps the field in double-quotes when it
    /// contains a comma, double-quote, newline, or carriage return.
    static func escapeCSVField(_ s: String) -> String {
        // Per scalar: a comma or quote followed by a combining mark still
        // needs quoting, and every quote scalar is doubled.
        let scalars = s.unicodeScalars
        guard scalars.contains(",") || scalars.contains("\"")
                || scalars.contains("\n") || scalars.contains("\r") else {
            return s
        }
        let doubled = ScalarText.doubling("\"", in: s)
        return "\"\(doubled)\""
    }
}
