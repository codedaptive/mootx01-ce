// CorpusIngestQueueTests fixtures: the helpers, fakes and fixtures its test files share.

import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Testing
@testable import CorpusKit

extension CorpusIngestQueueTests {
    func checkBatchCallbackBeforeReplies(serial: Bool) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Corpus(storage: try await runBlockingTestWork { try makeScratchStorage() })
            let sink = EncodedDepthSink()
            await corpus.setOnEncoded { ids, _ in
                let depth = try? await corpus.ingestQueueDepth()
                await sink.record(ids: ids, inFlight: depth?.inFlight)
            }
            try await corpus.mountIngestQueue()
            if serial {
                await corpus._armIngestFailureHook { _ in }
            }
            let queue = try #require(await corpus.ingestQueue)
            let completions = try queueTerminalEvents(queue)
            let expected: Set<String> = ["batch-a", "batch-b"]
            try await corpus.enqueueIngestBatch([
                (text: "alpha batch content", sourceID: "batch-a", now: fixedNow),
                (text: "beta batch content", sourceID: "batch-b", now: fixedNow)
            ])
            var seen: Set<String> = []
            for await ids in sink.events {
                seen.formUnion(ids)
                if expected.isSubset(of: seen) { break }
            }
            let calls = await sink.calls
            #expect(seen == expected)
            for call in calls {
                #expect(call.inFlight == call.ids.count,
                        "onEncoded must precede every terminal reply in its drain pass")
                #expect((call.inFlight ?? 0) > 0,
                        "onEncoded must observe claimed jobs before terminal replies")
            }
            try await awaitTerminalJobs(completions, count: expected.count, stream: CorpusContentEngine.encodeStreamID)
            await corpus.dropIngestQueue()
        }
    }

    func checkRawBatchCallbackBeforeReplies(
        jobs: [Job], expectedIDs: Set<String>, expectedStatuses: [String: String]
    ) async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            let corpus = try await Corpus(storage: storage)
            let sink = EncodedDepthSink()
            await corpus.setOnEncoded { ids, _ in
                let depth = try? await corpus.ingestQueueDepth()
                await sink.record(ids: ids, inFlight: depth?.inFlight)
            }
            try await corpus.mountIngestQueue()
            let queue = try #require(await corpus.ingestQueue)
            #expect(try await queue.send(batch: jobs) == jobs.count)

            if !expectedIDs.isEmpty {
                for await _ in sink.events { break }
                let calls = await sink.calls
                #expect(calls.count == 1)
                let call = try #require(calls.first)
                #expect(Set(call.ids) == expectedIDs)
                #expect(call.ids.count == expectedIDs.count)
                #expect(call.inFlight == jobs.count,
                        "onEncoded must observe every claimed job before any reply")
            }

            try await corpus.awaitIngestDrain(timeout: .seconds(20))
            let queueStorage = try SQLiteStorage(
                configuration: storage.configuration.queueSibling(filename: "queue.sqlite"))
            try await PersistenceKitBackend.openSchema(on: queueStorage)
            let rows = try await queueStorage.rowStore.query(
                table: "queuekit_jobs",
                where: .eq(Column(table: "queuekit_jobs", name: "stream_id"),
                           .text(Corpus.encodeStreamID.rawValue)),
                orderBy: [], limit: nil, offset: nil)
            #expect(rows.count == jobs.count)
            for job in jobs {
                let row = try #require(rows.first { $0["id"] == .text(job.id.rawValue) })
                #expect(row["status"] == .text("done"))
                #expect(row["signal_status"] == .text(try #require(expectedStatuses[job.id.rawValue])))
            }
            #expect(await sink.calls.count == (expectedIDs.isEmpty ? 0 : 1))
            await corpus.dropIngestQueue()
        }
    }

    /// A Sendable sink that records the sourceIDs handed to `onEncoded`.
    actor EncodedIDSink {
        private(set) var ids: [String] = []
        func add(_ batch: [String]) { ids.append(contentsOf: batch) }
    }

    actor EncodedDepthSink {
        struct Call: Sendable {
            let ids: [String]
            let inFlight: Int?
        }

        private(set) var calls: [Call] = []
        nonisolated let events: AsyncStream<[String]>
        private let continuation: AsyncStream<[String]>.Continuation

        init() {
            let (events, continuation) = AsyncStream<[String]>.makeStream()
            self.events = events
            self.continuation = continuation
        }

        func record(ids: [String], inFlight: Int?) {
            calls.append(Call(ids: ids, inFlight: inFlight))
            continuation.yield(ids)
        }
    }

    /// A throwaway transient ingest fault for the at-least-once test.
    struct InjectedTransientIngestError: Error {}

    /// Tracks which sourceIDs have already had their single transient failure
    /// injected. `@Sendable` closure → lock-guarded.
    final class FirstAttemptFailureSet: @unchecked Sendable {
        private let lock = NSLock()
        private var failed: Set<String> = []
        /// Returns true the FIRST time a sourceID is seen (fail once), false after.
        func shouldFailFirstAttempt(_ id: String) -> Bool {
            lock.lock(); defer { lock.unlock() }
            return failed.insert(id).inserted
        }
    }
}
