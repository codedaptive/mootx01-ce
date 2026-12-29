import CorpusKit
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

@Suite("P06 wing lexicon source revisions")
struct P06WingLexiconStoreTests {
    private let now = Date(timeIntervalSince1970: 1_790_000_000)
    private let wingID = "2f17c1ab-86b5-48a1-9d46-80e077660701"

    private func document(_ id: String, revision: Int64, text: String) -> WingLexiconDocument {
        WingLexiconDocument(id: id, revision: revision,
            digest: String(repeating: String((id.utf8.first ?? 97) % 16, radix: 16), count: 64),
            text: text, rawState: 0, rawSensitivity: 0)
    }

    private func mutation(_ id: String, previous: WingLexiconDocument?, current: WingLexiconDocument?) -> WingLexiconChange {
        WingLexiconChange(sourceID: id, previous: previous, current: current)
    }

    private func countsRow(_ storage: any Storage) async throws -> PersistedCounts {
        try #require(try await CorpusProviderCountsStore(storage: storage).load(
            modelID: WingLexiconStore.modelID(wingID: wingID), modelVersion: "wing-lexicon-current-v1"))
    }

    /// One 501-document batch reads the counts checkpoint once and writes it once,
    /// not once per document or once per reference `IN` chunk: 501 ids span two
    /// `WingLexiconStore.referenceChunk` (500) chunks in both the reference lookup
    /// and the reference delete loops.
    @Test func batchFoldReadsAndWritesTheCountsCheckpointOnce() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        let store = WingLexiconStore(storage: storage)
        let mutations = (0..<501).map { i in
            let source = document(String(format: "source-%05d", i), revision: 1,
                                  text: "anchor word\(i % 13) word\(i % 17) batch")
            return mutation(source.id, previous: nil, current: source)
        }
        let access = CountsAccess()
        let wingID = wingID, now = now
        try await storage.transaction(isolation: .serializable) { tx in
            try await store.foldMutations(wingID: wingID, changes: mutations, now: now,
                into: CountingRows(base: tx.rowStore, access: access))
        }
        #expect(access.reads == 1, "one checkpoint read for 501 drawers in two reference chunks")
        #expect(access.writes == 1, "one checkpoint write for 501 drawers in two reference chunks")
        #expect(try await countsRow(storage).documentCount == 501)
        await storage.close()
    }
}

/// Reads and writes of the wing counts table.
private final class CountsAccess: @unchecked Sendable {
    private let lock = NSLock()
    private var counted = (reads: 0, writes: 0)
    var reads: Int { lock.withLock { counted.reads } }
    var writes: Int { lock.withLock { counted.writes } }
    func read(_ table: String) { if table == "corpus_provider_counts" { lock.withLock { counted.reads += 1 } } }
    func write(_ table: String) { if table == "corpus_provider_counts" { lock.withLock { counted.writes += 1 } } }
}

/// Row store that counts reads and writes of the wing counts table.
private struct CountingRows: RowStore {
    let base: any RowStore
    let access: CountsAccess
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        access.write(table); return try await base.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        access.write(table); return try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        access.write(table); return try await base.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        access.write(table); return try await base.delete(table: table, where: predicate)
    }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        access.write(table); return try await base.insertSync(table: table, values: values)
    }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        access.write(table); return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        access.write(table); return try await base.deleteSync(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        access.read(table); return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        access.read(table); return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        access.read(table); return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int { try await base.count(table: table, where: predicate) }
}
