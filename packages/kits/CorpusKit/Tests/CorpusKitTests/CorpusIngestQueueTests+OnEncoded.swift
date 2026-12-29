// CorpusIngestQueueTests: on encoded tests. The suite and its traits are declared in CorpusIngestQueueTests.swift.
// Past 150 lines: the onEncoded callback's eight cases, over the batch shapes (encoded, serial, refused, empty, undecodable), each on when the callback fires against the batch's reply.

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
    // MARK: - onEncoded coordination callback
    /// The `onEncoded` callback fires after a drained batch ingests, carrying
    /// the encoded sourceIDs — the seam the orchestrator uses to coordinate the
    /// LocusKit room rollup without CorpusKit reaching into LocusKit.
    @Test func onEncodedFiresWithEncodedSourceIDs() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let corpus = try await Corpus(storage: try await runBlockingTestWork { try makeScratchStorage() })
            let sink = EncodedIDSink()
            await corpus.setOnEncoded { ids, _ in await sink.add(ids) }
            try await corpus.mountIngestQueue()

            try await corpus.enqueueIngest("alpha content one", sourceID: "src-A", now: fixedNow)
            try await corpus.enqueueIngest("beta content two", sourceID: "src-B", now: fixedNow)
            try await corpus.awaitIngestDrain(timeout: .seconds(20))

            let seen = Set(await sink.ids)
            #expect(seen.contains("src-A"), "onEncoded must report src-A")
            #expect(seen.contains("src-B"), "onEncoded must report src-B")

            await corpus.dropIngestQueue()
        }
    }

    @Test(.timeLimit(.minutes(1)))
    func onEncodedFiresBeforeTheBatchIsReplied() async throws {
        try await checkBatchCallbackBeforeReplies(serial: false)
    }

    @Test(.timeLimit(.minutes(1)))
    func onEncodedFiresBeforeTheBatchIsRepliedOnTheSerialPath() async throws {
        try await checkBatchCallbackBeforeReplies(serial: true)
    }

    @Test(.timeLimit(.minutes(1)))
    func onEncodedFiresBeforeARefusedJobIsReplied() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            try await storage.migrate(to: BundleStore.schemaDeclaration)
            _ = try await storage.rowStore.insert(table: "chunks", values: [
                "id": .uuid(UUID()),
                "source_id": .text("top-seam"),
                "start_offset": .int(0),
                "length": .int(3),
                "text": .text("top"),
                "hlc": .hlc(HLC(physicalTime: 1, logicalCount: 0, nodeID: 1)),
                "metadata": .json(Data("{}".utf8)),
                "created_at": .timestamp(Date(timeIntervalSince1970: 0)),
                "physical_time": .int(Int64.max),
                "logical_count": .int(Int64(Int32.max)),
                "node_id": .int(1)
            ])
            let corpus = try await Corpus(storage: storage)
            let sink = EncodedDepthSink()
            await corpus.setOnEncoded { ids, _ in
                let depth = try? await corpus.ingestQueueDepth()
                await sink.record(ids: ids, inFlight: depth?.inFlight)
            }
            try await corpus.mountIngestQueue()
            try await corpus.enqueueIngest(
                "Text refused at the top.", sourceID: "refused", now: fixedNow)
            var seen: Set<String> = []
            for await ids in sink.events {
                seen.formUnion(ids)
                if seen.contains("refused") { break }
            }
            let calls = await sink.calls
            #expect(seen == ["refused"])
            for call in calls {
                #expect(call.inFlight == 1,
                        "onEncoded must see the refused job in flight before its blocked reply")
                #expect((call.inFlight ?? 0) > 0,
                        "onEncoded must observe claimed jobs before terminal replies")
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
            #expect(rows.count == 1)
            #expect(rows.first?["status"] == .text("done"))
            #expect(rows.first?["signal_status"] == .text("blocked"),
                    "a permanent refusal must still end blocked")
            #expect(await corpus.ingestRefusedContent() == ["refused": CorpusKitError.counterExhausted])
            await corpus.dropIngestQueue()
        }
    }

    @Test(.timeLimit(.minutes(1)))
    func onEncodedFiresBeforeAnEmptyTextJobIsReplied() async throws {
        let stamp = HLC(physicalTime: 42, logicalCount: 0, nodeID: 1)
        let empty = try IngestJob(sourceID: "empty", text: "", capturedAt: fixedNow)
            .toJob(streamID: Corpus.encodeStreamID, submittedAt: stamp)
        let ordinary = try IngestJob(sourceID: "ordinary", text: "ordinary content", capturedAt: fixedNow)
            .toJob(streamID: Corpus.encodeStreamID, submittedAt: stamp)
        try await checkRawBatchCallbackBeforeReplies(
            jobs: [empty, ordinary], expectedIDs: ["empty", "ordinary"],
            expectedStatuses: [empty.id.rawValue: "done", ordinary.id.rawValue: "done"])
    }

    @Test(.timeLimit(.minutes(1)))
    func onEncodedFiresBeforeAnAllEmptyBatchIsReplied() async throws {
        let stamp = HLC(physicalTime: 42, logicalCount: 0, nodeID: 1)
        let first = try IngestJob(sourceID: "empty-a", text: "", capturedAt: fixedNow)
            .toJob(streamID: Corpus.encodeStreamID, submittedAt: stamp)
        let second = try IngestJob(sourceID: "empty-b", text: "", capturedAt: fixedNow)
            .toJob(streamID: Corpus.encodeStreamID, submittedAt: stamp)
        try await checkRawBatchCallbackBeforeReplies(
            jobs: [first, second], expectedIDs: ["empty-a", "empty-b"],
            expectedStatuses: [first.id.rawValue: "done", second.id.rawValue: "done"])
    }

    @Test(.timeLimit(.minutes(1)))
    func onEncodedFiresBeforeAnUndecodableJobIsReplied() async throws {
        let stamp = HLC(physicalTime: 42, logicalCount: 0, nodeID: 1)
        let ordinary = try IngestJob(sourceID: "ordinary", text: "ordinary content", capturedAt: fixedNow)
            .toJob(streamID: Corpus.encodeStreamID, submittedAt: stamp)
        let undecodable = Job(id: JobID.generate(), streamID: Corpus.encodeStreamID,
                              submittedAt: stamp, priority: 50, payload: Data("not an ingest job".utf8))
        try await checkRawBatchCallbackBeforeReplies(
            jobs: [ordinary, undecodable], expectedIDs: ["ordinary"],
            expectedStatuses: [ordinary.id.rawValue: "done", undecodable.id.rawValue: "blocked"])
    }

    @Test(.timeLimit(.minutes(1)))
    func onEncodedIsSkippedForAnAllUndecodableBatch() async throws {
        let stamp = HLC(physicalTime: 42, logicalCount: 0, nodeID: 1)
        let first = Job(id: JobID.generate(), streamID: Corpus.encodeStreamID,
                        submittedAt: stamp, priority: 50, payload: Data("not an ingest job".utf8))
        let second = Job(id: JobID.generate(), streamID: Corpus.encodeStreamID,
                         submittedAt: stamp, priority: 50, payload: Data("also not an ingest job".utf8))
        try await checkRawBatchCallbackBeforeReplies(
            jobs: [first, second], expectedIDs: [],
            expectedStatuses: [first.id.rawValue: "blocked", second.id.rawValue: "blocked"])
    }
}
