// DatasetTools+ParseTypedValue.swift
// Raw cell text to TypedValue.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

extension DatasetTools {

    /// Convert a raw string cell (or nil for empty/missing) to a TypedValue.
    /// Nonfinite numeric strings remain text to preserve the supplied value and spelling.
    static func parseTypedValue(_ raw: String?, as type_: ColumnType) -> TypedValue {
        guard let s = raw else { return .null }
        switch type_ {
        case .int:
            if let i = Int64(s) { return .int(i) }
            return s.isEmpty ? .null : .text(s)
        case .float:
            if let d = Double(s), d.isFinite { return .float(d) }
            return s.isEmpty ? .null : .text(s)
        case .bool:
            switch s.lowercased() {
            case "true", "1", "yes": return .bool(true)
            case "false", "0", "no": return .bool(false)
            default: return .text(s)
            }
        case .text:
            return .text(s)
        default:
            // uuid, timestamp, blob, etc. — stored as text in v1.
            return .text(s)
        }
    }
}
