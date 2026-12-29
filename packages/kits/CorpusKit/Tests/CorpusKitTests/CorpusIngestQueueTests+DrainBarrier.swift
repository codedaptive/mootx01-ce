import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import Testing
@testable import CorpusKit

extension CorpusIngestQueueTests {
    @Test func barrierCompletesWhileADrainRuns() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            try await withBarrierCorpus(suppressDrainers: false) { corpus in
                try await corpus.enqueueIngest(
                    "tungsten carbide cutting insert for lathe tooling", sourceID: "one", now: fixedNow)
                try await corpus.enqueueIngest(
                    "molybdenum disulfide dry film lubricant coating", sourceID: "two", now: fixedNow)
                try await corpus.awaitIngestDrain(timeout: .seconds(20))
                #expect(try await !corpus.recall("tungsten carbide tooling", limit: 5, now: fixedNow).isEmpty)
                #expect(try await corpus.ingestQueueDepth() == (pending: 0, inFlight: 0))
            }
        }
    }

    @Test func barrierWithoutDrainProgressTimesOutWithDrainTimeout() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            try await withBarrierCorpus(suppressDrainers: true) { corpus in
                try await corpus.enqueueIngest("tungsten carbide tooling", sourceID: "one", now: fixedNow)
                try await corpus.enqueueIngest("molybdenum lubricant coating", sourceID: "two", now: fixedNow)
                do {
                    try await corpus.awaitIngestDrain(timeout: .milliseconds(200))
                    Issue.record("Expected a drain timeout")
                } catch let error as CorpusKitError {
                    #expect(error == .drainTimeout(pending: 2, inFlight: 0))
                    #expect(String(describing: error) == "encode drain made no progress: 2 pending, 0 in flight")
                }
            }
        }
    }

    @Test func barrierClaimsNothing() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            try await withBarrierCorpus(suppressDrainers: true) { corpus in
                try await corpus.enqueueIngest("tungsten carbide tooling", sourceID: "one", now: fixedNow)
                try await corpus.enqueueIngest("molybdenum lubricant coating", sourceID: "two", now: fixedNow)
                await #expect(throws: CorpusKitError.drainTimeout(pending: 2, inFlight: 0)) {
                    try await corpus.awaitIngestDrain(timeout: .milliseconds(200))
                }
                #expect(try await corpus.ingestQueueDepth() == (pending: 2, inFlight: 0))
                #expect(try await corpus.recall("tungsten carbide tooling", limit: 5, now: fixedNow).isEmpty)
            }
        }
    }

    private func withBarrierCorpus(
        suppressDrainers: Bool, body: (Corpus) async throws -> Void
    ) async throws {
        let directory = TestScratch.directory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: directory.appendingPathComponent("estate.sqlite3"), busyTimeout: 5.0)))
        let encode = DrainLease(directory: directory, stream: "encode", instanceToken: "barrier-peer")
        let importing = DrainLease(directory: directory, stream: "import", instanceToken: "barrier-peer")
        defer { encode.release(); importing.release() }
        if suppressDrainers {
            try #require(encode.tryAcquire(now: Date().addingTimeInterval(3600)))
            try #require(importing.tryAcquire(now: Date().addingTimeInterval(3600)))
        }
        let corpus = try await Corpus(storage: storage)
        do {
            try await corpus.mountIngestQueue()
            try await body(corpus)
        } catch {
            await corpus.dropIngestQueue()
            throw error
        }
        await corpus.dropIngestQueue()
    }
}
