@testable import CorpusKit
import CorpusKitProviders
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import Testing

@Suite(.serialized, .scratchDirectory)
struct ProviderTrainOwedTests {
    @Test(arguments: Row.allCases)
    func providerTrainOwed(_ row: Row) async throws {
        let storage = try makeScratchStorage()
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        if row != .none {
            _ = try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
            try await CorpusDocumentStore(storage: storage).put("harbour ferry lantern", id: "a", now: now)
            try await CorpusProviderConfigurationStore(storage: storage).markCurrent("earlier-generation", now: now)
        }
        let engine = try await CorpusContentEngine(
            standaloneOn: storage, models: [.randomIndexing(provider: RandomIndexingProvider())])
        let queueConfig = try storage.configuration.queueSibling(filename: "queue.sqlite")

        if row == .queueOpenFailure {
            guard case .sqlite(let url, _) = queueConfig.backend else {
                Issue.record("Expected a SQLite queue sibling")
                return
            }
            try #require(!FileManager.default.fileExists(atPath: url.path))
            try Data("not a sqlite database".utf8).write(to: url)
            await #expect(throws: (any Error).self) {
                try await engine.providerTrainOwed()
            }
            await storage.close()
            return
        }
        if row == .queueReadFailure {
            guard case .sqlite(let url, _) = queueConfig.backend else {
                Issue.record("Expected a SQLite queue sibling")
                return
            }
            _ = try await engine.liveEncodeContentIDs()
            try renameQueueTable(url, sql: "ALTER TABLE queuekit_jobs RENAME TO hidden_queuekit_jobs")
            await #expect(throws: (any Error).self) {
                try await engine.providerTrainOwed()
            }
            try renameQueueTable(url, sql: "ALTER TABLE hidden_queuekit_jobs RENAME TO queuekit_jobs")
            await engine.dropIngestQueue()
            await storage.close()
            return
        }

        if row == .pending || row == .claimed || row == .done || row == .anyFingerprint {
            try await engine.reconcileConfiguredProviders(now: now)
        }
        let queueStorage = try SQLiteStorage(configuration: queueConfig)
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let queue = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))
        let stream = StreamID(rawValue: "corpus-provider-train")
        var completedID: JobID?
        if row == .claimed || row == .done {
            let claimed = try await queue.drain(stream: stream, limit: 1)
            #expect(claimed.count == 1)
            if row == .done {
                let job = try #require(claimed.first?.job)
                completedID = job.id
                try await queue.reply(to: job.id, status: .done, artifacts: [])
            }
        }
        let before = Set(try await queue.liveJobs(stream: stream).map(\.id))
        switch row {
        case .pending, .claimed, .anyFingerprint:
            #expect(before.count == 1)
            if row == .anyFingerprint {
                let other = try await CorpusContentEngine(standaloneOn: storage, models: [.deterministic])
                #expect(try await other.providerTrainOwed() == true)
            } else {
                #expect(try await engine.providerTrainOwed() == true)
            }
            #expect(Set(try await queue.liveJobs(stream: stream).map(\.id)) == before)
            if row == .pending {
                #expect(try await queue.drain(stream: stream, limit: 1).count == 1)
            } else if row == .claimed {
                #expect(Set(try await queue.inFlight().map(\.id)) == before)
            }
        case .done:
            #expect(before.isEmpty)
            #expect(try await engine.providerTrainOwed() == false)
            let id = try #require(completedID)
            #expect(try await queue.completed(streamID: stream).map(\.id) == [id])
        case .none:
            #expect(before.isEmpty)
            #expect(try await engine.providerTrainOwed() == false)
        case .queueOpenFailure, .queueReadFailure:
            Issue.record("Queue failure row returned unexpectedly")
        }
        await queueStorage.close()
        await storage.close()
    }
}
