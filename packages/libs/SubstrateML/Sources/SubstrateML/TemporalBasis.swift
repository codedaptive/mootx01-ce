// TemporalBasis.swift
//
// Part of Deterministic Contradiction Projection v0.1; the overview is in ConflictProjection.swift.

import Foundation
import CryptoKit

// MARK: - Time

/// Validity basis (SUBSTRATEML_SPEC §5.27, Time semantics). Closed
/// semantics; `unknown` is distinct
/// from all-time.
public enum TemporalBasis: Equatable, Sendable {
    case point(epochSeconds: Int64)
    case interval(from: Int64, to: Int64)
    case unknown

    public var canonicalBytes: String {
        switch self {
        case .point(let t): return "t:pt:\(t)"
        case .interval(let a, let b): return "t:iv:\(a):\(b)"
        case .unknown: return "t:unknown"
        }
    }

    /// Closed-interval overlap; `nil` when either side is unknown
    /// (unknown is a tri-state, never coerced to a boolean).
    public func overlaps(_ other: TemporalBasis) -> Bool? {
        func range(_ b: TemporalBasis) -> (Int64, Int64)? {
            switch b {
            case .point(let t): return (t, t)
            case .interval(let a, let z): return (a, z)
            case .unknown: return nil
            }
        }
        guard let a = range(self), let b = range(other) else { return nil }
        return a.0 <= b.1 && b.0 <= a.1
    }

    /// Malformed interval (from > to) — an InvalidInput condition.
    public var isMalformed: Bool {
        if case .interval(let a, let b) = self { return a > b }
        return false
    }
}
