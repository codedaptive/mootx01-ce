// VectorStore+CommittedServingRows.swift
//
// The committed serving rows at a set of logical positions, read in one
// transaction (SPEC B-13h mirror order): the read a contended batch mirror,
// the commit-notification install (SPEC B-3f) and resident recovery use so
// they apply the row the table holds after the commit, not the payload a
// write carried. Read per model at the registry serving generation selected
// in the same transaction, `payloadQueryIDChunk` item ids per statement.

import Foundation
import PersistenceKit

extension VectorStore {

    /// The serving row at each of `positions` as `rows` holds it, in the
    /// order of their first appearance, each position once. A position with
    /// no serving row, or one whose row does not decode, maps to nil, as
    /// `_servingRow` returns nil for it. Run inside a serializable
    /// transaction so every model's generation and rows come from one
    /// snapshot.
    static func _committedServingRows(
        at positions: [VKLogicalPos], in rows: any RowStore
    ) async throws -> [ServingRowUpdate] {
        var seen = Set<VKLogicalPos>()
        let ordered = positions.filter { seen.insert($0).inserted }
        var found: [VKLogicalPos: (payload: VectorPayload, modelVersion: String, generation: Int64)] = [:]
        for (modelID, modelPositions) in Dictionary(grouping: ordered, by: \.modelID) {
            let generation = try await _registryServingGeneration(for: modelID, in: rows)
            let wanted = Set(modelPositions)
            let items = Array(Set(modelPositions.map(\.itemID))).sorted()
            for start in stride(from: 0, to: items.count, by: payloadQueryIDChunk) {
                let chunk = items[start..<min(start + payloadQueryIDChunk, items.count)].map { TypedValue.text($0) }
                let matched = try await rows.query(
                    table: "vectors",
                    where: .and([
                        .in(Column(table: "vectors", name: "item_id"), chunk),
                        .eq(Column(table: "vectors", name: "model_id"), .text(modelID)),
                        .eq(Column(table: "vectors", name: "generation"), .int(generation)),
                    ]),
                    orderBy: [], limit: nil, offset: nil)
                for row in matched {
                    guard let address = _vectorPosition(of: row.values), wanted.contains(address.position),
                          let payload = decodePayload(from: row),
                          case let .text(modelVersion) = row["model_version"] ?? .null else { continue }
                    found[address.position] = (payload: payload, modelVersion: modelVersion, generation: generation)
                }
            }
        }
        return ordered.map { (position: $0, row: found[$0]) }
    }

    /// `_committedServingRows(at:in:)` in a serializable transaction of its own.
    func _readCommittedServingRows(at positions: [VKLogicalPos]) async throws -> [ServingRowUpdate] {
        guard !positions.isEmpty else { return [] }
        return try await storage.transaction(isolation: .serializable) { txn in
            try await Self._committedServingRows(at: positions, in: txn.rowStore)
        }
    }

    /// The logical position and generation a `vectors` row's values name, or
    /// nil when any of them is missing or out of range.
    static func _vectorPosition(of values: [String: TypedValue]) -> (position: VKLogicalPos, generation: Int64)? {
        guard case let .text(item)? = values["item_id"],
              case let .int(index)? = values["vector_index"], index >= 0, index <= Int64(UInt32.max),
              case let .text(model)? = values["model_id"],
              case let .int(generation)? = values["generation"] else { return nil }
        return (VKLogicalPos(itemID: item, vectorIndex: UInt32(index), modelID: model), generation)
    }
}
