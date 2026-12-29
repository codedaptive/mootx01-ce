import PersistenceKit
import Testing

private struct DefaultGroupedRowStore: RowStore {
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        throw StorageError.featureGated(feature: "insert")
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        throw StorageError.featureGated(feature: "upsert")
    }
    func update(table: String, values: [String: TypedValue], where: StoragePredicate) async throws -> Int {
        throw StorageError.featureGated(feature: "update")
    }
    func delete(table: String, where: StoragePredicate) async throws -> Int {
        throw StorageError.featureGated(feature: "delete")
    }
    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        throw StorageError.featureGated(feature: "query")
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        throw StorageError.featureGated(feature: "count")
    }
}

struct RowStoreCountGroupedDefaultTests {
    @Test func countGroupedDefaultThrowsFeatureGated() async throws {
        let store: any RowStore = DefaultGroupedRowStore()
        await #expect(throws: StorageError.featureGated(feature: "countGrouped")) {
            _ = try await store.countGrouped(table: "items", groupBy: .column("parent"), where: nil)
        }
    }
}
