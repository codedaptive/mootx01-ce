import Foundation
import PersistenceKit

/// The ids of the chunk rows held for `source`.
public func chunkIDs(_ storage: any Storage, source: String) async throws -> Set<UUID> {
    let rows = try await storage.rowStore.query(
        table: "chunks",
        where: .eq(Column(table: "chunks", name: "source_id"), .text(source)),
        orderBy: [], limit: nil, offset: nil)
    return Set(rows.compactMap { row -> UUID? in
        if case let .uuid(id)? = row["id"] { return id }
        if case let .text(text)? = row["id"] { return UUID(uuidString: text) }
        return nil
    })
}
