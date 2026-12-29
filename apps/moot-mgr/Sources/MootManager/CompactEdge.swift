// CompactEdge.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

/// Compact wire-format edge for the `/api/graph` response.
///
/// Each edge encodes as a JSON array with a four-field structural prefix:
/// `[sourceIndex, targetIndex, weight, edgeTypeOrdinal]`.
///
/// Explicit edges with a factual lifespan append second offsets from the
/// payload's shared `edgeTimeOrigin`:
/// `[sourceIndex, targetIndex, weight, edgeTypeOrdinal, bornOffset]` or
/// `[sourceIndex, targetIndex, weight, edgeTypeOrdinal, bornOffset, deadOffset]`.
/// Derived edges have no honest single birth instant and remain four fields.
///
/// UUID endpoints are replaced with integer indices into the parallel `ids`
/// array, and the edge-type string with a small integer: per-edge UUIDs and
/// object keys dominate the size of a large graph payload.
///
/// Edge-type ordinal mapping (matches app.js `edgeTypeNames` constant):
/// - 0 = "tunnel"      (default, most common)
/// - 1 = "kgFact"
/// - 2 = "association"
/// - 3 = "nmf_bond"
public struct CompactEdge: Encodable, Sendable, Equatable {
    /// Index of the source node in the parallel `ids` array.
    public let si: Int
    /// Index of the target node in the parallel `ids` array.
    public let ti: Int
    /// Raw edge weight in [0, 1].
    public let w: Double
    /// Edge-type ordinal: 0=tunnel, 1=kgFact, 2=association, 3=nmf_bond.
    public let et: Int
    /// Seconds after GraphPayload.edgeTimeOrigin when an explicit edge was
    /// created. Nil for derived present-day inference edges.
    public let born: Int64?
    /// Seconds after GraphPayload.edgeTimeOrigin when tombstoned. Nil while live.
    public let dead: Int64?

    public init(si: Int, ti: Int, w: Double, et: Int,
                born: Int64? = nil, dead: Int64? = nil) {
        self.si = si; self.ti = ti; self.w = w; self.et = et
        self.born = born; self.dead = dead
    }

    /// Map an ARIA edge-type string to its compact ordinal.
    public static func edgeTypeOrdinal(_ type: String) -> Int {
        switch type {
        case "kgFact":      return 1
        case "association": return 2
        case "nmf_bond":    return 3
        default:            return 0  // "tunnel" and any unrecognised type
        }
    }

    /// Encodes a variable-length flat array. Derived edges remain the original
    /// four-field shape; explicit edges append only the temporal values they own.
    public func encode(to encoder: Encoder) throws {
        var c = encoder.unkeyedContainer()
        try c.encode(si)
        try c.encode(ti)
        try c.encode(w)
        try c.encode(et)
        if born != nil || dead != nil {
            try c.encode(born)
        }
        if let dead { try c.encode(dead) }
    }
}
