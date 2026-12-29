import Foundation
import LocusKit
import PersistenceKit

/// One recall's reward-trace rows as a job on the per-estate queue, stream
/// `recall-trace` (GENIUSLOCUSKIT_SPEC "Reward traces leave the reply path").
///
/// Keys are snake_case; `recalled_at_millis` is the
/// recall's `now` in epoch milliseconds, which the writer uses to stamp the
/// source transaction; each row's `recalled_at` is the PersistenceKit
/// millisecond text form (`YYYY-MM-DDTHH:MM:SS.fffZ`, `ISO8601.string(from:)`).
struct RecallTraceJob: Codable, Equatable, Sendable {
    /// The queue stream the trace jobs travel on.
    static let streamID = "recall-trace"

    /// The recall's `now`, epoch milliseconds.
    let recalledAtMillis: Int64
    /// The trace rows, in hit order.
    let rows: [Row]

    /// One `RecallTraceItem` in wire form: every field `insertRecallTraces` writes.
    struct Row: Codable, Equatable, Sendable {
        let id: String
        let target: String
        let recalledAt: Date
        let score: Double?
        let operationalBitmap: Int64
        let door: String?
        let composition: String?
        let laneRanks: String?

        private enum CodingKeys: String, CodingKey {
            case id, target, score, door, composition
            case recalledAt = "recalled_at"
            case operationalBitmap = "operational_bitmap"
            case laneRanks = "lane_ranks"
        }

        init(_ item: RecallTraceItem) {
            id = item.id
            target = item.target
            recalledAt = item.recalledAt
            score = item.score
            operationalBitmap = item.operationalBitmap
            door = item.door
            composition = item.composition
            laneRanks = item.laneRanks
        }

        /// Reads a row; a `recalled_at` that is not timestamp text fails the
        /// decode, so the writer replies the whole job Blocked.
        init(from decoder: Decoder) throws {
            let c = try decoder.container(keyedBy: CodingKeys.self)
            id = try c.decode(String.self, forKey: .id)
            target = try c.decode(String.self, forKey: .target)
            let text = try c.decode(String.self, forKey: .recalledAt)
            guard let instant = ISO8601.date(from: text) else {
                throw DecodingError.dataCorruptedError(
                    forKey: .recalledAt, in: c, debugDescription: "recalled_at is not ISO8601 text: \(text)")
            }
            recalledAt = instant
            score = try c.decodeIfPresent(Double.self, forKey: .score)
            operationalBitmap = try c.decode(Int64.self, forKey: .operationalBitmap)
            door = try c.decodeIfPresent(String.self, forKey: .door)
            composition = try c.decodeIfPresent(String.self, forKey: .composition)
            laneRanks = try c.decodeIfPresent(String.self, forKey: .laneRanks)
        }

        /// Writes every key; an absent optional is JSON `null`, as the Rust
        /// port writes it.
        func encode(to encoder: Encoder) throws {
            var c = encoder.container(keyedBy: CodingKeys.self)
            try c.encode(id, forKey: .id)
            try c.encode(target, forKey: .target)
            try c.encode(ISO8601.string(from: recalledAt), forKey: .recalledAt)
            try c.encode(score, forKey: .score)
            try c.encode(operationalBitmap, forKey: .operationalBitmap)
            try c.encode(door, forKey: .door)
            try c.encode(composition, forKey: .composition)
            try c.encode(laneRanks, forKey: .laneRanks)
        }
    }

    private enum CodingKeys: String, CodingKey {
        case rows
        case recalledAtMillis = "recalled_at_millis"
    }

    /// The job for one recall: its rows as built, stamped with the recall's instant.
    init(items: [RecallTraceItem], recalledAt: Date) {
        recalledAtMillis = ISO8601.epochMilliseconds(from: recalledAt)
        rows = items.map(Row.init)
    }

    /// The rows back as the `RecallTraceItem`s the writer inserts.
    func items() -> [RecallTraceItem] {
        rows.map { row in
            RecallTraceItem(
                id: row.id, target: row.target, recalledAt: row.recalledAt, score: row.score,
                operationalBitmap: row.operationalBitmap, door: row.door,
                composition: row.composition, laneRanks: row.laneRanks)
        }
    }
}
