// VaultTools+DatasetValueLabels.swift
// Parsers for the labels the vault dataset round trip reads.

import LocusKit
import PersistenceKit

extension VaultTools {

    /// Parse a vault CSV header label back to ColumnType (case-insensitive).
    /// Unknown labels default to .text.
    static func columnTypeFromLabel(_ label: String) -> ColumnType {
        switch label.uppercased() {
        case "INT", "INTEGER": return .int
        case "FLOAT", "REAL", "DOUBLE": return .float
        case "BOOL", "BOOLEAN": return .bool
        default: return .text
        }
    }

    /// Map a frontmatter sensitivity label to AdjectiveSensitivity.
    static func vaultSensitivityToAdjectiveSensitivity(
        from label: String?
    ) -> AdjectiveSensitivity {
        switch label?.lowercased() {
        case "elevated":   return .elevated
        case "restricted": return .restricted
        case "secret":     return .secret
        default:           return .normal
        }
    }
}
