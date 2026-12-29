// TypedConflictValue.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

// MARK: - Typed values

/// A typed canonical value (SUBSTRATEML_SPEC §5.27, Canonical serialization).
/// `canonicalBytes` is the identity
/// serialization — byte-for-byte specified, and free
/// of locale, floating point, and unordered collections.
public enum TypedConflictValue: Equatable, Sendable {
    case boolean(Bool)
    /// Base-10 integer.
    case integer(Int64)
    /// Exact decimal: integer mantissa and decimal exponent (scale).
    /// `1500000` is `(1500000, 0)`; `12.50` normalizes to `(125, 1)`.
    /// No floating point anywhere — comparison is exact after scale
    /// alignment, and serialization strips trailing fraction zeros.
    case decimal(mantissa: Int64, scale: UInt8)
    /// Whole seconds (exact unit conversion only: h×3600, min×60).
    case duration(seconds: Int64)
    /// Explicit-format calendar date.
    case date(year: Int, month: Int, day: Int)
    /// Epoch seconds.
    case instant(Int64)
    /// Numeric dot-separated version components.
    case version([Int])
    /// A member of a rule's closed enum set: (ruleID, canonical token).
    /// The token is NFC, lowercased, whitespace-collapsed, trimmed;
    /// membership was checked by the normalizer that built this value.
    case enumToken(ruleID: String, token: String)
    /// A canonical scoped entity identifier (NFC, trimmed).
    case entityID(String)
    /// A normalized string (NFC, trimmed, whitespace-collapsed, case
    /// preserved). Equality only — similarity never proves anything.
    case string(String)

    /// The canonical identity bytes (SUBSTRATEML_SPEC §5.27, Canonical serialization).
    public var canonicalBytes: String {
        switch self {
        case .boolean(let b): return "b:\(b ? "true" : "false")"
        case .integer(let i): return "i:\(i)"
        case .decimal(let mantissa, let scale):
            // Strip trailing fraction zeros by reducing scale while the
            // mantissa divides by 10; integral values render undotted.
            var m = mantissa
            var s = Int(scale)
            while s > 0 && m % 10 == 0 { m /= 10; s -= 1 }
            if s == 0 { return "d:\(m)" }
            let negative = m < 0
            let digits = String(m.magnitude)
            let padded = String(repeating: "0", count: max(0, s + 1 - digits.count)) + digits
            let cut = padded.index(padded.endIndex, offsetBy: -s)
            let intPart = String(padded[..<cut])
            let fracPart = String(padded[cut...])
            return "d:\(negative ? "-" : "")\(intPart).\(fracPart)"
        case .duration(let secs): return "dur:\(secs)"
        case .date(let y, let m, let d):
            return String(format: "dt:%04d-%02d-%02d", y, m, d)
        case .instant(let t): return "ts:\(t)"
        case .version(let comps):
            return "v:" + comps.map(String.init).joined(separator: ".")
        case .enumToken(let ruleID, let token): return "e:\(ruleID)#\(token)"
        case .entityID(let id): return "id:\(id)"
        case .string(let s): return "s:\(s)"
        }
    }

    /// Exact equivalence — canonical-byte equality. (Equivalent units
    /// were folded by the normalizer; `1h` and `60min` both became
    /// `dur:3600` before ever reaching a comparison.)
    public func isEquivalent(to other: TypedConflictValue) -> Bool {
        canonicalBytes == other.canonicalBytes
    }
}
