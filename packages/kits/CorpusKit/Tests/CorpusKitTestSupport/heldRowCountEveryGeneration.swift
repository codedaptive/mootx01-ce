import Foundation
import PersistenceKit

/// The number of `ids` that have a `vectors` row for `model` in any generation.
/// It reads the raw table: the vector store's reads see the serving generation only.
public func heldRowCountEveryGeneration(base: any Storage, ids: some Collection<UUID>, model: String) async throws -> Int {
    var count = 0
    for id in ids {
        let rows = try await base.rowStore.query(table: "vectors", where: .and([
            .eq(Column(table: "vectors", name: "item_id"), .text(id.uuidString)),
            .eq(Column(table: "vectors", name: "model_id"), .text(model))
        ]), orderBy: [], limit: nil, offset: nil)
        if !rows.isEmpty { count += 1 }
    }
    return count
}
