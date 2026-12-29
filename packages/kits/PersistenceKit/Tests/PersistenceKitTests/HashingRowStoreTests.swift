import PersistenceKit
import SubstrateTypes
import Testing

private actor GroupedCountRecordingStore: RowStore {
    private(set) var calls: [(String, GroupKey, StoragePredicate?)] = []

    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        calls.append((table, groupBy, predicate))
        return [RowGroupCount(key: "a", count: 2), RowGroupCount(key: "z", count: 1)]
    }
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

struct HashingRowStoreTests {
    @Test func countGroupedForwardsToBacking() async throws {
        let backing = GroupedCountRecordingStore()
        let store: any RowStore = HashingRowStore(
            backing: backing,
            config: HashOnWriteConfig(
                hashableTables: [], hashProvider: { _, _, _ in ContentHash.tombstone },
                parentChainProvider: { _, _ in nil }))
        let result = try await store.countGrouped(
            table: "items", groupBy: .asciiLowercased("parent"),
            where: .lt(Column(table: "items", name: "n"), .int(4)))
        #expect(result == [RowGroupCount(key: "a", count: 2), RowGroupCount(key: "z", count: 1)])
        let calls = await backing.calls
        #expect(calls.count == 1)
        let call = try #require(calls.first)
        #expect(call.0 == "items")
        #expect(call.1 == .asciiLowercased("parent"))
        if case .lt(let column, let value) = call.2 {
            #expect(column == Column(table: "items", name: "n"))
            #expect(value == .int(4))
        } else {
            Issue.record("Expected the n < 4 predicate to reach the backing store")
        }
    }
}
