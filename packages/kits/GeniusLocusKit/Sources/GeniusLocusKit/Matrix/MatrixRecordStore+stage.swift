import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    /// Deterministic, bounded batches make retry into the same staging generation
    /// idempotent. A watermark never denotes partially stored cells.
    package func stage(estateID: UUID, tier: MatrixTier, generation: String, now: Date,
                       cellLimit: Int = defaultCellLimit) async throws {
        let size = tier.fieldPresence.count + tier.coOccurrence.count + tier.temporalCausality.count
            + tier.coOccurrenceDecayed.count + tier.temporalCausalityDecayed.count
        guard size <= cellLimit else { throw MatrixRecordError.workingSetLimit("matrix cell budget exceeded") }
        try Task.checkCancellation()
        let keys = Self.cellKeys(tier)
        let count = keys.count
        try await storage.rowStore.upsert(table: "matrix_generations", values: [
            "estate_id": .text(Self.estateKey(estateID)), "generation": .text(generation),
            "phase": .text("staging"), "cell_count": .int(Int64(count)),
            "live_row_count": .int(tier.liveRowCount),
            "last_physical_ms": .int(tier.lastHLC.physicalTime), "last_logical": .int(Int64(tier.lastHLC.logicalCount)),
            "last_node": .int(Int64(tier.lastHLC.nodeID)),
            "temporal_physical_ms": .int(tier.temporalWatermarkHLC.physicalTime),
            "temporal_logical": .int(Int64(tier.temporalWatermarkHLC.logicalCount)),
            "temporal_node": .int(Int64(tier.temporalWatermarkHLC.nodeID)),
            "decayed_as_of_ms": .int(tier.decayedAsOfMs),
            "updated_at": .timestamp(now)
        ], conflictColumns: ["estate_id", "generation"])
        var cursor = 0
        while cursor < count {
            try Task.checkCancellation()
            let end = min(cursor + Self.batchSize, count)
            let batch = keys[cursor..<end].map { Self.cellRow(tier, key: $0) }
            try await storage.transaction(isolation: .serializable) { tx in
                for var row in batch {
                    row["estate_id"] = .text(Self.estateKey(estateID)); row["generation"] = .text(generation)
                    try await tx.rowStore.upsert(table: "matrix_cells", values: row,
                                                conflictColumns: ["estate_id", "generation", "cell_id"])
                }
            }
            cursor = end
            await Task.yield()
        }
        guard try await storage.rowStore.count(table: "matrix_cells", where:
            Self.generationPredicate("matrix_cells", estateID, generation)) == count else {
            throw MatrixRecordError.corrupt("staging generation cell count mismatch")
        }
        _ = try await storage.rowStore.update(table: "matrix_generations", values: ["phase": .text("ready")],
            where: Self.generationPredicate("matrix_generations", estateID, generation))
    }

    private static func parts(_ coord: MatrixValueCoord) -> [String] {
        switch coord.value {
        case .null: [coord.fieldPath, "null", ""]
        case .bitmap(let value): [coord.fieldPath, "bitmap", String(value)]
        case .integer(let value): [coord.fieldPath, "integer", String(value)]
        case .string(let value): [coord.fieldPath, "string", value]
        case .bytes(let value): [coord.fieldPath, "bytes", Data(value).base64EncodedString()]
        }
    }
    private enum CellKey {
        case field(MatrixFieldCell), occurrence(MatrixCoOccurKey), temporal(MatrixTemporalKey)
    }
    private static func cellKeys(_ tier: MatrixTier) -> [CellKey] {
        tier.fieldPresence.keys.map(CellKey.field)
        + tier.coOccurrence.keys.map(CellKey.occurrence)
        + tier.coOccurrenceDecayed.keys.filter { tier.coOccurrence[$0] == nil }.map(CellKey.occurrence)
        + tier.temporalCausality.keys.map(CellKey.temporal)
        + tier.temporalCausalityDecayed.keys.filter { tier.temporalCausality[$0] == nil }.map(CellKey.temporal)
    }
    private static func cellRow(_ tier: MatrixTier, key: CellKey) -> [String: TypedValue] {
        func row(_ family: String, _ a: [String], _ b: [String], _ lag: Int, _ count: Int64?, _ decay: Double?) -> [String: TypedValue] {
            let key = ([family] + a + b + [String(lag)]).map { "\($0.utf8.count):\($0)" }.joined()
            return ["cell_id": .text(key), "family": .text(family),
                    "a_field": .text(a[0]), "a_kind": .text(a[1]), "a_value": .text(a[2]),
                    "b_field": .text(b[0]), "b_kind": .text(b[1]), "b_value": .text(b[2]),
                    "lag": .int(Int64(lag)), "count": count.map(TypedValue.int) ?? .null, "decayed": decay.map(TypedValue.float) ?? .null]
        }
        switch key {
        case .field(let key):
            return row("f", [key.fieldPath, "bit", String(key.bitPosition)], ["", "", ""], 0, tier.fieldPresence[key], nil)
        case .occurrence(let key):
            let a = parts(key.a), b = parts(key.b)
            let ascending = a.lexicographicallyPrecedes(b, by: { $0.utf8.lexicographicallyPrecedes($1.utf8) })
            return row("o", ascending ? a : b, ascending ? b : a, 0, tier.coOccurrence[key], tier.coOccurrenceDecayed[key])
        case .temporal(let key):
            return row("t", parts(key.source), parts(key.target), key.lagBucket, tier.temporalCausality[key], tier.temporalCausalityDecayed[key])
        }
    }
}
