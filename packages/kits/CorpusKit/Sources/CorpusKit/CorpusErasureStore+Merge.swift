import Foundation
import PersistenceKit
import SubstrateTypes

extension CorpusErasureStore {
    static func heldStamp(sourceID: String, rows: any RowStore) async throws -> HLC? {
        let held = try await rows.query(
            table: tableName, where: .eq(Column(table: tableName, name: "source_id"), .text(sourceID)),
            orderBy: [], limit: nil, offset: nil)
        return try held.map { try storedFact($0).stamp }.max()
    }

    /// Append a source/stamp fact, without raising or overwriting any held row.
    static func merge(sourceID: String, stamp: HLC, rows: any RowStore, sync: Bool) async throws -> HLC {
        let frontier = try await heldStamp(sourceID: sourceID, rows: rows)
        let key = erasureUUID(for: sourceID, stamp: stamp)
        let existing = try await rows.query(
            table: tableName, where: keyPredicate(key), orderBy: [], limit: 1, offset: nil)
        if let row = existing.first {
            _ = try storedFact(row)
            return max(frontier ?? stamp, stamp)
        }
        let values: [String: TypedValue] = [
            "id": .uuid(key), "source_id": .text(sourceID),
            "physical_time": .int(stamp.physicalTime), "logical_count": .int(Int64(stamp.logicalCount)),
            "node_id": .int(Int64(stamp.nodeID))
        ]
        if sync {
            _ = try await rows.insertSync(table: tableName, values: values)
        } else {
            _ = try await rows.insert(table: tableName, values: values)
        }
        return max(frontier ?? stamp, stamp)
    }
}
