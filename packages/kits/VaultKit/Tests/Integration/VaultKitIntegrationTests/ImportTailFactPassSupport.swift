import GeniusLocusKit
import Testing
import LocusKit
import PersistenceKit
import SubstrateTypes
import VaultKitTestSupport

struct ImportTailHookStorage: ForwardingStorage {
    let base: any Storage
    var afterInsert: @Sendable (String, [String: TypedValue]) async throws -> Void = { _, _ in }
    var beforeProjectedQuery: @Sendable (String, StoragePredicate?, [String]?) async throws -> Void = { _, _, _ in }

    var rowStore: any RowStore {
        ImportTailHookRowStore(base: base.rowStore, afterInsert: afterInsert, beforeProjectedQuery: beforeProjectedQuery)
    }
}

private struct ImportTailHookRowStore: RowStore {
    let base: any RowStore
    let afterInsert: @Sendable (String, [String: TypedValue]) async throws -> Void
    let beforeProjectedQuery: @Sendable (String, StoragePredicate?, [String]?) async throws -> Void

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        let result = try await base.insert(table: table, values: values)
        try await afterInsert(table, values)
        return result
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await base.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await beforeProjectedQuery(table, predicate, columns)
        return try await base.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                          limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await base.querySkipCorrupt(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await base.count(table: table, where: predicate)
    }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.insertSync(table: table, values: values)
    }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.deleteSync(table: table, where: predicate)
    }
}

actor EstateHandleCloser {
    let kit: GeniusLocusKit
    var handle: EstateHandle?

    init(kit: GeniusLocusKit) { self.kit = kit }
    func setHandle(_ handle: EstateHandle) { self.handle = handle }
    func close() async throws {
        try await kit.close(try #require(handle))
    }
}

struct InjectedFactPassFailure: Error {}

/// Fail the projected `kg_facts` query matching the first retired-holder page's
/// predicate. Inline fact capture and palace dedup use other query shapes.
func failFactPassQuery(
    _ table: String, _ predicate: StoragePredicate?, _ columns: [String]?
) async throws {
    if table == "kg_facts", columns == ["id"],
       case .and(let clauses)? = predicate, clauses.count == 1,
       case .and(let terms) = clauses[0], terms.count == 2,
       case .gte(Column(table: "kg_facts", name: "g_state_cluster"),
                 .int(Int64(RowState.activeClusterUpperBoundRaw))) = terms[0],
       case .bitmaskAll(Column(table: "kg_facts", name: "operationalBitmap"),
                        mask: KGFact.factVectorsIndexedFlag) = terms[1] {
        throw InjectedFactPassFailure()
    }
}
