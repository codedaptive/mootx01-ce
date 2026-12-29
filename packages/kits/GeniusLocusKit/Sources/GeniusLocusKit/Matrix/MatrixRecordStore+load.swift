import Foundation
import PersistenceKit
import SubstrateTypes

extension MatrixRecordStore {
    public func load(estateID: UUID, cellLimit: Int = defaultCellLimit) async throws -> MatrixTier? {
        guard let generation = try await activeGeneration(estateID: estateID) else { return nil }
        return try await loadGeneration(estateID: estateID, generation: generation, cellLimit: cellLimit)
    }

    package func loadGeneration(estateID: UUID, generation: String, cellLimit: Int = defaultCellLimit) async throws -> MatrixTier {
        guard let meta = try await storage.rowStore.query(table: "matrix_generations",
            where: Self.generationPredicate("matrix_generations", estateID, generation), orderBy: [], limit: 1, offset: nil).first,
            Self.text(meta.values, "phase") == "ready" else {
            throw MatrixRecordError.corrupt("missing completed generation metadata")
        }
        let last = try Self.watermark(meta, prefix: "last")
        let temporal = try Self.watermark(meta, prefix: "temporal")
        let count = Int(Self.int(meta.values, "cell_count"))
        guard count >= 0, count <= cellLimit else { throw MatrixRecordError.workingSetLimit("stored matrix cell budget exceeded") }
        var f: [MatrixFieldCell: Int64] = [:], o: [MatrixCoOccurKey: Int64] = [:]
        var t: [MatrixTemporalKey: Int64] = [:], od: [MatrixCoOccurKey: Double] = [:], td: [MatrixTemporalKey: Double] = [:]
        var offset = 0
        var lastCellID: String?
        while offset < count {
            try Task.checkCancellation()
            let cursor = lastCellID
            var predicate = Self.generationPredicate("matrix_cells", estateID, generation)
            if let cursor { predicate = .and([predicate, .gt(Column(table: "matrix_cells", name: "cell_id"), .text(cursor))]) }
            let rows = try await storage.rowStore.query(table: "matrix_cells",
                where: predicate,
                orderBy: [OrderClause(column: Column(table: "matrix_cells", name: "cell_id"), direction: .ascending)],
                limit: Self.batchSize, offset: nil)
            guard !rows.isEmpty else { throw MatrixRecordError.corrupt("truncated matrix generation") }
            for row in rows {
                let v = row.values, n = Self.int(v, "count")
                let decay: Double? = if case let .float(value)? = row["decayed"] { value } else { nil }
                switch Self.text(v, "family") {
                case "f":
                    guard let bit = Int(Self.text(v, "a_value")), (0...63).contains(bit) else { throw MatrixRecordError.corrupt("invalid field bit") }
                    f[MatrixFieldCell(fieldPath: Self.text(v, "a_field"), bitPosition: bit)] = n
                case "o":
                    let key = MatrixCoOccurKey(try Self.coord(v, "a"), try Self.coord(v, "b"))
                    if case .int? = row["count"] { o[key] = n }; if let decay { od[key] = decay }
                case "t":
                    let key = MatrixTemporalKey(source: try Self.coord(v, "a"), target: try Self.coord(v, "b"), lagBucket: Int(Self.int(v, "lag")))
                    if case .int? = row["count"] { t[key] = n }; if let decay { td[key] = decay }
                default: throw MatrixRecordError.corrupt("unknown matrix cell family")
                }
            }
            offset += rows.count
            lastCellID = rows.last.flatMap { if case let .text(id)? = $0["cell_id"] { id } else { nil } }
        }
        guard offset == count else { throw MatrixRecordError.corrupt("matrix count mismatch") }
        return MatrixTier(fieldPresence: f, coOccurrence: o, temporalCausality: t,
            liveRowCount: Self.int(meta.values, "live_row_count"), lastHLC: last, temporalWatermarkHLC: temporal,
            coOccurrenceDecayed: od, temporalCausalityDecayed: td, decayedAsOfMs: Self.int(meta.values, "decayed_as_of_ms"))
    }

    private static func coord(_ v: [String: TypedValue], _ prefix: String) throws -> MatrixValueCoord {
        let value: UnifiedAuditValue
        let payload = text(v, prefix + "_value")
        switch text(v, prefix + "_kind") {
        case "null": value = .null
        case "bitmap": guard let n = UInt64(payload) else { throw MatrixRecordError.corrupt("invalid bitmap") }; value = .bitmap(n)
        case "integer": guard let n = Int64(payload) else { throw MatrixRecordError.corrupt("invalid integer") }; value = .integer(n)
        case "string": value = .string(payload)
        case "bytes": guard let bytes = Data(base64Encoded: payload) else { throw MatrixRecordError.corrupt("invalid bytes") }; value = .bytes(Array(bytes))
        default: throw MatrixRecordError.corrupt("invalid coordinate kind")
        }
        return MatrixValueCoord(fieldPath: text(v, prefix + "_field"), value: value)
    }
}
