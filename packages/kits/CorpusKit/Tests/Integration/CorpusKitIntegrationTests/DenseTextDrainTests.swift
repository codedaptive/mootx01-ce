// These tests drain the real ingest queue (QueueKit on in-memory storage), so they are integration.

import Testing
import CorpusKitTestSupport
@testable import CorpusKit

private func drainDenseRecord(_ record: CorpusContentRecord, engine: CorpusContentEngine) async throws {
    try await engine.mountIngestQueue()
    let queue = try #require(await engine.ingestQueue)
    let completions = try queueTerminalEvents(queue)
    try await engine.enqueueChangeBatch([
        (change: .upsert(id: record.id, revision: record.revision, digest: record.digest),
         cursor: nil, writeInstant: denseTestNow)
    ])
    try await awaitTerminalJobs(completions, count: 1, stream: CorpusContentEngine.encodeStreamID)
    await engine.dropIngestQueue()
}

@Suite struct DenseTextDrainTests {
    @Test func queueDrainEmbedsVerbatimTextNotFacts() async throws {
        let provider = DenseRecordingProvider()
        let record = denseTestRecord("a")
        let engine = try await denseTestEngine([record], provider: provider)
        try await drainDenseRecord(record, engine: engine)
        #expect(await provider.recordedInputs() == ["plain words"])
    }

    @Test func perRecordAndDrainWriteTheSameVectors() async throws {
        let provider = DenseRecordingProvider()
        let record = denseTestRecord("b")
        let engine = try await denseTestEngine([denseTestRecord("a"), record], provider: provider)
        try await engine.indexContent(id: "a", now: denseTestNow)
        try await drainDenseRecord(record, engine: engine)
        let vectors = await engine.sharedVectorStore
        for lane: UInt32 in [0, 1] {
            let direct = try #require(try await vectors.getPayload(itemID: "a", vectorIndex: lane, modelID: "dense-facts-test"))
            let drained = try #require(try await vectors.getPayload(itemID: "b", vectorIndex: lane, modelID: "dense-facts-test"))
            #expect(direct == drained, "lane \(lane) payloads must match")
        }
    }
}
