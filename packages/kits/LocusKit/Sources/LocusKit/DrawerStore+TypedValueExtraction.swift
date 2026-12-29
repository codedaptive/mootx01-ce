// DrawerStore+TypedValueExtraction.swift
//
// TypedValue extraction helpers.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// These read a StorageRow cell into the Swift type LocusKit's
    /// value structs expect. PersistenceKit's SQLite backend decodes
    /// bitmap/timestamp/uuid columns to their declared cases. The InMemory
    /// backend returns cells as written, so TEXT or INT dates can reach
    /// these reads.
    ///
    /// INTENTIONAL CONTRACT: the empty-string sentinel for udcCode and
    /// the .text/.int type-tolerant decode of VALID values remain as
    /// non-throwing total projections. Two reads throw: `date(table:column:_:)`,
    /// on a non-empty stored TEXT string that cannot be parsed to a date, and
    /// the lineageID path in `drawerFromRow`, on a non-empty lineage text that
    /// is not a UUID or on a row with neither an id nor a lineage. Each is
    /// unambiguous corruption rather than an absent value.

    static func string(_ v: TypedValue?) -> String {
        switch v {
        case .text(let s): return s
        case .uuid(let u): return u.uuidString
        default: return ""
        }
    }

    static func optString(_ v: TypedValue?) -> String? {
        switch v {
        case .text(let s): return s
        case .none, .some(.null): return nil
        default: return nil
        }
    }

    static func int64(_ v: TypedValue?) -> Int64 {
        switch v {
        case .int(let i), .bitmap(let i): return i
        case .bool(let b): return b ? 1 : 0
        default: return 0
        }
    }

    static func optInt(_ v: TypedValue?) -> Int? {
        switch v {
        case .int(let i), .bitmap(let i): return Int(i)
        default: return nil
        }
    }

    /// Decode a required (non-nullable) date column from a `StorageRow` cell.
    ///
    /// - `.timestamp`: decoded by the SQLite backend — returned directly.
    /// - `.int`: milliseconds since the Unix epoch.
    /// - `.text("")` or absent: column is NULL or an empty-string sentinel —
    ///   returns `Date(timeIntervalSince1970: 0)`. This is the legitimate
    ///   absent-value path, not corruption.
    /// - `.text(s)` where `s` is a non-empty, non-parseable ISO 8601 string:
    ///   the stored value is corrupt. Throws
    ///   `LocusKitError.corruptStoredValue` so the caller surfaces the
    ///   problem rather than silently fabricating an epoch-0 date that
    ///   could misrepresent tombstone state or ordering.
    static func date(table: String, column: String, _ v: TypedValue?) throws -> Date {
        switch v {
        case .timestamp(let d): return d
        case .int(let ms): return Date(timeIntervalSince1970: Double(ms) / 1000)
        case .text(let s):
            if s.isEmpty { return Date(timeIntervalSince1970: 0) }
            guard let parsed = ISO8601.date(from: s) else {
                throw LocusKitError.corruptStoredValue(
                    table: table,
                    column: column,
                    storedText: s
                )
            }
            return parsed
        default: return Date(timeIntervalSince1970: 0)
        }
    }

    static func optDate(_ v: TypedValue?) -> Date? {
        switch v {
        case .timestamp(let d): return d
        case .text(let s): return ISO8601.date(from: s)
        default: return nil
        }
    }

    static func optDouble(_ v: TypedValue?) -> Double? {
        switch v {
        case .float(let d): return d
        case .int(let i): return Double(i)
        case .null, nil: return nil
        default: return nil
        }
    }
}
