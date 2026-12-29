import CorpusKit
import CorpusKitSchemaMigrations
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import QueueKit
import Testing

extension UpgradeCorpusSchemaTests {
    @Test(arguments: [1, 2, 3])
    func countsBelow4AreInvalidatedWithOneReindexOwed(stored: Int) async throws {
        let storage = try makeScratchStorage()
        try await seedCounts(storage, version: stored)
        let queue = try await makeUpgradeQueue()
        for _ in 0..<2 {
            try await upgradeCorpusSchema(
                storage: storage, admission: mintSchemaUpgradeAdmission(), queue: queue,
                models: [.deterministic], now: Self.storeRowsNow)
        }

        #expect(try await storage.currentSchemaVersion(for: "CorpusKitCounts") == 4)
        #expect(try await storage.rowStore.count(table: "corpus_provider_vocab", where: nil) == 0)
        let rows = try await countsRows(storage)
        #expect(rows.map { $0["model_id"] } == [.text("lsa-v1"), .text("random-indexing-v1")])
        #expect(rows.map { $0["counts"] } == [.blob(Data()), .blob(Data())])
        #expect(rows.map { $0["doc_count"] } == [.int(7), .int(42)])
        #expect(rows.map { $0["vocab_size"] } == [.int(9), .int(17)])
        #expect(try await manifestRows(storage) == [
            ["key": .text("corpus_reindex_required"), "value": .text("1")]
        ])
        let jobs = try await queue.drain(limit: 10).map { $0.job }
        #expect(jobs.map(\.streamID.rawValue) == ["reindex"])
        #expect(jobs.map(\.payload) == [Data(#"{"kind":"full_reindex"}"#.utf8)])
        await storage.close()
    }

    @Test(arguments: [1, 2, 3])
    func countsStayWhenTheRebuildCannotBeQueued(stored: Int) async throws {
        let storage = try makeScratchStorage()
        try await seedCounts(storage, version: stored)
        let bytes = try databaseBytes(storage)
        await #expect(throws: CorpusKitError.storeUnavailable(
            "corpus migrate counts: the counts rebuild could not be queued")) {
            try await upgradeCorpusSchema(
                storage: storage, admission: mintSchemaUpgradeAdmission(),
                queue: QueueKit(backend: RefusedWriteBackend()), models: [.deterministic], now: Self.storeRowsNow)
        }
        #expect(try databaseBytes(storage) == bytes)
        #expect(try await storage.currentSchemaVersion(for: "CorpusKitCounts") == stored)
        #expect(try await countsRows(storage).map { $0["counts"] } == [.blob(Data([7])), .blob(Data([42]))])
        #expect(try await manifestRows(storage).isEmpty)
        await storage.close()
    }

    @Test func standaloneCountsUpgradeWithoutManifestQueuesOneReindex() async throws {
        let storage = try makeScratchStorage()
        try await seedCounts(storage, version: 3, withManifest: false)
        let queue = try await makeUpgradeQueue()
        #expect(try await !storage.tableExists("manifest"))
        for _ in 0..<2 {
            await #expect(throws: Never.self) {
                try await upgradeCorpusSchema(
                    storage: storage, admission: mintSchemaUpgradeAdmission(), queue: queue,
                    models: [.deterministic], now: Self.storeRowsNow)
            }
            #expect(try await storage.currentSchemaVersion(for: "CorpusKitCounts") == 4)
            #expect(try await countsRows(storage).map { $0["counts"] } == [.blob(Data()), .blob(Data())])
            let jobs = try await queue.liveJobs(stream: StreamID(rawValue: "reindex"))
            #expect(jobs.count == 1)
            #expect(jobs.map(\.payload) == [Data(#"{"kind":"full_reindex"}"#.utf8)])
        }
        #expect(try await !storage.tableExists("manifest"))
        await storage.close()
    }

    @Test func standaloneCountsUpgradeWithoutManifestRefusesWhenNotQueued() async throws {
        let storage = try makeScratchStorage()
        try await seedCounts(storage, version: 3, withManifest: false)
        #expect(try await !storage.tableExists("manifest"))
        let before = try await countsRows(storage).map(\.values)
        await #expect(throws: CorpusKitError.storeUnavailable(
            "corpus migrate counts: the counts rebuild could not be queued")) {
            try await upgradeCorpusSchema(
                storage: storage, admission: mintSchemaUpgradeAdmission(),
                queue: QueueKit(backend: RefusedWriteBackend()), models: [.deterministic], now: Self.storeRowsNow)
        }
        #expect(try await storage.currentSchemaVersion(for: "CorpusKitCounts") == 3)
        #expect(try await countsRows(storage).map(\.values) == before)
        #expect(try await !storage.tableExists("manifest"))
        await storage.close()
    }

    @Test func countsAt4AreLeftAlone() async throws {
        let storage = try makeScratchStorage()
        try await seedCounts(storage, version: 4)
        let queue = try await makeUpgradeQueue()
        let bytes = try databaseBytes(storage)
        try await upgradeCorpusSchema(
            storage: storage, admission: mintSchemaUpgradeAdmission(), queue: queue,
            models: [.deterministic], now: Self.storeRowsNow)

        #expect(try databaseBytes(storage) == bytes)
        #expect(try await countsRows(storage).map { $0["counts"] } == [.blob(Data([7])), .blob(Data([42]))])
        #expect(try await storage.rowStore.count(table: "corpus_provider_vocab", where: nil) == 1)
        #expect(try await manifestRows(storage).isEmpty)
        #expect(try await queue.pendingCount() == 0)
        await storage.close()
    }

    private func countsRows(_ storage: any Storage) async throws -> [StorageRow] {
        try await storage.rowStore.query(
            table: "corpus_provider_counts", where: nil,
            orderBy: [OrderClause(
                column: Column(table: "corpus_provider_counts", name: "model_id"), direction: .ascending)],
            limit: nil, offset: nil)
    }

    private func manifestRows(_ storage: any Storage) async throws -> [[String: TypedValue]] {
        try await storage.rowStore.query(
            table: "manifest", where: nil, orderBy: [], limit: nil, offset: nil).map(\.values)
    }
}
