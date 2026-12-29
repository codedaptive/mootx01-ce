// MatrixCoOccurKey.swift
//
// The symmetric O-matrix key of the matrix tier. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

/// Canonical-ordered pair of `MatrixValueCoord` for the symmetric O
/// matrix. Two captures co-occurring on (a, b) and (b, a) feed the
/// same cell; canonical ordering keeps the storage map symmetric.
public struct MatrixCoOccurKey: Hashable, Sendable, Codable {
    public let a: MatrixValueCoord
    public let b: MatrixValueCoord

    public init(_ x: MatrixValueCoord, _ y: MatrixValueCoord) {
        // Canonical order: compare by fieldPath, then by the value's canonicalRank.
        if Self.lexLess(x, y) {
            self.a = x
            self.b = y
        } else {
            self.a = y
            self.b = x
        }
    }

    private static func lexLess(
        _ x: MatrixValueCoord,
        _ y: MatrixValueCoord
    ) -> Bool {
        if x.fieldPath != y.fieldPath {
            return x.fieldPath < y.fieldPath
        }
        return x.value.canonicalRank < y.value.canonicalRank
    }
}

// MARK: - UnifiedAuditValue ordering

fileprivate extension UnifiedAuditValue {
    /// Stable rank used only for canonical pair ordering in
    /// `MatrixCoOccurKey`. Not exposed; the ordering itself does not
    /// need to be domain-meaningful, only deterministic across replicas.
    var canonicalRank: Int {
        switch self {
        case .null: return 0
        case .bitmap(let v): return 1 &+ Int(truncatingIfNeeded: v)
        case .integer(let v): return 2 &+ Int(truncatingIfNeeded: v)
        case .string(let s): return 3 &+ s.hashValue
        case .bytes(let b): return 4 &+ b.count
        }
    }
}
