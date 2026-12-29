import CorpusKit
import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import SQLite3
import SynapseKit
import Testing

extension OpenWritesNothingTests {
    static let now = Date(timeIntervalSince1970: 1_700_000_000)
    static let foreignConsumer = "foreign-consumer"
    static let tombstoneID = "a"

    func storage(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
    }

    func estateURL() -> URL {
        TestScratch.directory.appendingPathComponent("open-writes-\(UUID().uuidString).sqlite3")
    }

    struct EngineFixture {
        let url: URL
        let base: SQLiteStorage
        let keys: [VectorRepresentationKey]
        let bitmap: Int64
    }

    func engineFixture() async throws -> EngineFixture {
        let url = estateURL()
        let base = try storage(url)
        let provider = RandomIndexingProvider()
        let engine = try await CorpusContentEngine(
            standaloneOn: base, models: [.randomIndexing(provider: provider), .deterministic])
        let documents = CorpusDocumentStore(storage: base)
        for (id, text) in [("a", "quick brown fox jumps"), ("b", "quick brown fox sleeps"), ("c", "slow green turtle")] {
            try await documents.put(text, id: id, now: Self.now)
        }
        try await engine.reindex(now: Self.now)
        try await engine.reconcileConfiguredProviders(now: Self.now)
        let keys = [0, 1].map { VectorRepresentationKey(
            modelID: provider.modelID, modelVersion: provider.modelVersion, vectorIndex: $0) }
        let claims = VectorRepresentationClaims(storage: base)
        for key in keys { try await claims.registerClaim(consumer: Self.foreignConsumer, key: key, now: Self.now) }
        try await engine.removeContent(id: Self.tombstoneID, now: Self.now)
        let state = try #require(try await engine.allIndexStates().first { $0.contentID == Self.tombstoneID })
        try #require(state.isRemoved && state.isSharedRowsRetained)
        let rows = try await base.rowStore.query(table: "vectors", where: .eq(
            Column(table: "vectors", name: "item_id"), .text(Self.tombstoneID)), orderBy: [], limit: nil, offset: nil)
        try #require(!rows.isEmpty)
        return EngineFixture(url: url, base: base, keys: keys, bitmap: state.operationalBitmap)
    }

    func openEngine(_ storage: any Storage) async throws {
        let engine = try await CorpusContentEngine(
            standaloneOn: storage, models: [.randomIndexing(provider: RandomIndexingProvider()), .deterministic])
        try await engine.reconcileConfiguredProviders(now: Self.now)
    }

    func pendingErasureFixture() async throws -> (url: URL, base: SQLiteStorage, covered: Set<UUID>) {
        let url = estateURL()
        let base = try storage(url)
        let receiver = try await twoSlotCorpus(base, trace: TrainingTrace())
        try await receiver.ingest(textS, sourceID: sourceS, now: tIngest)
        try await receiver.ingest(textT, sourceID: sourceT, now: tIngest)
        let covered = try await chunkIDs(base, source: sourceS)
        try #require(!covered.isEmpty)
        let sender = try await makeDevice("open-writes-sender")
        try await sender.corpus.expunge(sourceID: sourceS, now: tExpunge)
        let erasures = try await rowsIfPresent(sender.storage, table: CorpusErasureStore.tableName)
        try #require(!erasures.isEmpty)
        let inbound = CorpusKitSync.inboundStorage(wrapping: base)
        for row in erasures {
            _ = try await inbound.rowStore.upsertSync(
                table: CorpusErasureStore.tableName, values: row.values, conflictColumns: ["id"])
        }
        return (url, base, covered)
    }

    // Extract only a positive equality or IN restriction on the required key. A broad
    // predicate cannot pass merely because it mentions a covered ID elsewhere.
    func restrictedKeys(_ predicate: StoragePredicate?, column: String) -> Set<String>? {
        guard let predicate else { return nil }
        switch predicate {
        case let .eq(field, .text(value)) where field.name == column:
            return [value.lowercased()]
        case let .eq(field, .uuid(value)) where field.name == column:
            return [value.uuidString.lowercased()]
        case let .in(field, values) where field.name == column:
            var keys: Set<String> = []
            for value in values {
                switch value {
                case let .text(text): keys.insert(text.lowercased())
                case let .uuid(id): keys.insert(id.uuidString.lowercased())
                default: return nil
                }
            }
            return keys.isEmpty ? nil : keys
        case let .and(children):
            return children.compactMap { restrictedKeys($0, column: column) }.first
        case let .or(children):
            let branches = children.compactMap { restrictedKeys($0, column: column) }
            return branches.count == children.count && !branches.isEmpty ? branches.reduce(into: Set<String>()) { $0.formUnion($1) } : nil
        case let .literal(child): return restrictedKeys(child, column: column)
        default: return nil
        }
    }

    func isCleanup(_ write: RecordedWrite, allowed: Set<String>) -> Bool {
        guard write.surface == "row", write.operation == "delete",
              ["iix_termfreqs", "iix_doclens", "vectors"].contains(write.table),
              let keys = restrictedKeys(write.predicate, column: "item_id") else { return false }
        return !keys.isEmpty && keys.isSubset(of: allowed)
    }

    final class DataVersionProbe {
        let handle: OpaquePointer
        init(_ url: URL) throws {
            var db: OpaquePointer?
            let code = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
            guard code == SQLITE_OK, let db else { throw ProbeError.open(code) }
            handle = db
        }
        deinit { sqlite3_close(handle) }
        func version() throws -> Int32 {
            var statement: OpaquePointer?
            guard sqlite3_prepare_v2(handle, "PRAGMA data_version", -1, &statement, nil) == SQLITE_OK else {
                throw ProbeError.query
            }
            defer { sqlite3_finalize(statement) }
            guard sqlite3_step(statement) == SQLITE_ROW else { throw ProbeError.query }
            return sqlite3_column_int(statement, 0)
        }
    }
    enum ProbeError: Error { case open(Int32), query }
}
