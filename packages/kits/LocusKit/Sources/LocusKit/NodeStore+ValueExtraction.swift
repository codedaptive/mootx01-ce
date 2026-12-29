// NodeStore+ValueExtraction.swift
//
// Column value decoders used by `nodeFromRow` (NodeStore+RowDecoding.swift).

import Foundation
import MootProductIdentity
import OSLog
import EngramLib
import PersistenceKit
import SubstrateML
import SubstrateTypes

extension NodeStore {

    // MARK: - Value extraction helpers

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

    /// Decode a nullable BLOB column into a MerkleRoot.
    /// Accepts .blob (normal read-back) and returns nil for NULL.
    static func optMerkleRoot(_ v: TypedValue?) -> MerkleRoot? {
        switch v {
        case .blob(let data) where data.count == 32:
            return MerkleRoot(bytes: Array(data))
        case .none, .some(.null):
            return nil
        default:
            return nil
        }
    }

    static func int64(_ v: TypedValue?) -> Int64 {
        switch v {
        case .int(let i), .bitmap(let i): return i
        default: return 0
        }
    }

    /// Decode a required UUID column. Handles both .text (the TEXT column's
    /// read-back) and .uuid (a row held as written).
    static func uuid(
        table: String, column: String, _ v: TypedValue?
    ) throws -> UUID {
        switch v {
        case .uuid(let u): return u
        case .text(let s):
            guard let parsed = UUID(uuidString: s) else {
                throw LocusKitError.corruptStoredValue(
                    table: table, column: column, storedText: s)
            }
            return parsed
        default:
            throw LocusKitError.corruptStoredValue(
                table: table, column: column,
                storedText: String(describing: v))
        }
    }

    /// Decode an optional UUID column.
    static func optUuid(_ v: TypedValue?) -> UUID? {
        switch v {
        case .uuid(let u): return u
        case .text(let s): return UUID(uuidString: s)
        case .none, .some(.null): return nil
        default: return nil
        }
    }

    /// Decode a required HLC column. Handles .hlc (direct) and .int
    /// (SQLite read-back of packed HLC).
    static func hlcValue(
        table: String, column: String, _ v: TypedValue?
    ) throws -> HLC {
        switch v {
        case .hlc(let h): return h
        case .int(let i):
            return HLC(packed: UInt64(bitPattern: i))
        default:
            throw LocusKitError.corruptStoredValue(
                table: table, column: column,
                storedText: String(describing: v))
        }
    }

    /// Decode an optional HLC column.
    static func optHlc(_ v: TypedValue?) -> HLC? {
        switch v {
        case .hlc(let h): return h
        case .int(let i): return HLC(packed: UInt64(bitPattern: i))
        case .none, .some(.null): return nil
        default: return nil
        }
    }

    /// Decode a required date column.
    static func date(
        table: String, column: String, _ v: TypedValue?
    ) throws -> Date {
        switch v {
        case .timestamp(let d): return d
        case .text(let s):
            if s.isEmpty { return Date(timeIntervalSince1970: 0) }
            guard let parsed = ISO8601.date(from: s) else {
                throw LocusKitError.corruptStoredValue(
                    table: table, column: column, storedText: s)
            }
            return parsed
        default: return Date(timeIntervalSince1970: 0)
        }
    }

    /// Decode an optional date column.
    static func optDate(_ v: TypedValue?) -> Date? {
        switch v {
        case .timestamp(let d): return d
        case .text(let s): return ISO8601.date(from: s)
        default: return nil
        }
    }
}
