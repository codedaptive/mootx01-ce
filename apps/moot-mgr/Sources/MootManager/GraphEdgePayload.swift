// GraphEdgePayload.swift
//
// Codable payload for the moot-mgr loopback HTTP read-API (MOOT_MGR_SPEC §13, Routes).
// Metadata only: no rung/memory content is projected onto a read payload.

import Foundation

/// One graph edge (MOOT_MGR SPEC §11). Structural — taken from the governor's stored
/// topology snapshot; the array is empty when no snapshot exists.
public struct GraphEdgePayload: Codable, Sendable, Equatable {
    /// Source node id (UUID string).
    public let source: String
    /// Target node id (UUID string).
    public let target: String
    /// Edge kind: "tunnel" | "kgFact" | "association" | "nmf_bond".
    public let edgeType: String
    /// Raw edge weight in [0, 1].
    public let weight: Double
    /// ISO-8601 ingest timestamp for explicit tunnels. Nil for derived bonds.
    public let createdTs: String?
    /// ISO-8601 UTC tombstone timestamp (for the dissolve effect), or nil when the
    /// edge is alive now. Tombstoned tunnels ARE included in the graph payload
    /// with their real source/target so playback can render them within
    /// the dissolution window; they are excluded from adjacency upstream so
    /// they never shift community structure. kgFact derived edges remain
    /// live-facts-only: always nil here.
    public let tombstonedTs: String?
    /// Parsed once when the stored snapshot is decoded, then reused on every
    /// `/api/graph` poll. Kept off the wire by CodingKeys.
    let createdEpochSeconds: Int64?
    /// Parsed tombstone epoch, likewise cached and not encoded by this shape.
    let tombstonedEpochSeconds: Int64?

    public init(source: String, target: String, edgeType: String, weight: Double,
                createdTs: String? = nil, tombstonedTs: String?) {
        self.source = source
        self.target = target
        self.edgeType = edgeType
        self.weight = weight
        self.createdTs = createdTs
        self.tombstonedTs = tombstonedTs
        self.createdEpochSeconds = Self.epochSeconds(createdTs)
        self.tombstonedEpochSeconds = Self.epochSeconds(tombstonedTs)
    }

    private enum CodingKeys: String, CodingKey {
        case source, target, edgeType, weight, createdTs, tombstonedTs
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        source = try c.decode(String.self, forKey: .source)
        target = try c.decode(String.self, forKey: .target)
        edgeType = try c.decodeIfPresent(String.self, forKey: .edgeType) ?? "tunnel"
        weight = try c.decodeIfPresent(Double.self, forKey: .weight) ?? 0.5
        createdTs = try c.decodeIfPresent(String.self, forKey: .createdTs)
        tombstonedTs = try c.decodeIfPresent(String.self, forKey: .tombstonedTs)
        createdEpochSeconds = Self.epochSeconds(createdTs)
        tombstonedEpochSeconds = Self.epochSeconds(tombstonedTs)
    }

    /// Stored-snapshot compatibility shape. The compact public graph payload
    /// converts these strings to trailing epoch-second fields on CompactEdge.
    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        try c.encode(source, forKey: .source)
        try c.encode(target, forKey: .target)
        try c.encode(edgeType, forKey: .edgeType)
        try c.encode(weight, forKey: .weight)
        try c.encodeIfPresent(createdTs, forKey: .createdTs)
        try c.encode(tombstonedTs, forKey: .tombstonedTs)  // nil → null
    }

    /// Fast parser for the governor's canonical UTC ISO-8601 timestamps. It
    /// intentionally ignores fractional seconds because the compact replay
    /// contract uses epoch-second resolution. Non-UTC/non-canonical input
    /// degrades to nil rather than inventing a time.
    private static func epochSeconds(_ value: String?) -> Int64? {
        guard let value else { return nil }
        let b = Array(value.utf8)
        guard b.count >= 20, b.last == 90, // Z
              b[4] == 45, b[7] == 45, b[10] == 84,
              b[13] == 58, b[16] == 58 else { return nil }
        func digits(_ start: Int, _ count: Int) -> Int64? {
            var n: Int64 = 0
            for i in start..<(start + count) {
                let d = b[i]
                guard d >= 48 && d <= 57 else { return nil }
                n = n * 10 + Int64(d - 48)
            }
            return n
        }
        guard var year = digits(0, 4), let month = digits(5, 2),
              let day = digits(8, 2), let hour = digits(11, 2),
              let minute = digits(14, 2), let second = digits(17, 2),
              (1...12).contains(month), (1...31).contains(day),
              hour < 24, minute < 60, second < 61 else { return nil }
        year -= month <= 2 ? 1 : 0
        let era = (year >= 0 ? year : year - 399) / 400
        let yoe = year - era * 400
        let adjustedMonth = month + (month > 2 ? -3 : 9)
        let doy = (153 * adjustedMonth + 2) / 5 + day - 1
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy
        let days = era * 146_097 + doe - 719_468
        return days * 86_400 + hour * 3_600 + minute * 60 + second
    }
}
