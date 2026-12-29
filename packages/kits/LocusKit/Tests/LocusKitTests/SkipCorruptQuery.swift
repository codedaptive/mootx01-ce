// codechi:test zut
import PersistenceKit

struct SkipCorruptQuery: Sendable {
    let table: String
    let predicate: StoragePredicate?
    let orderBy: [OrderClause]
    let limit: Int?
    let offset: Int?
    let columns: [String]?

    func run(on rows: any RowStore) async throws -> (rows: [StorageRow], skipped: Int) {
        try await rows.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
                                        limit: limit, offset: offset, columns: columns)
    }
}
