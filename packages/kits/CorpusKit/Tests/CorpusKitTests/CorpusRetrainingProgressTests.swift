// A basis retrain reports progress once per batch. Over 6 documents in
// re-embed chunks of 5 so the estate spans two chunks, the callback sees
// training at 0/6, re-embedding at 5/6 and 6/6,
// and publishing at 6/6. The fixture keeps a full batch and a tail.

import Testing
import Foundation
import PersistenceKit
import CorpusKitProviders
@testable import CorpusKit
import CorpusKitTestSupport

private actor ProgressSource: CorpusContentSource {
    private var records: [String: CorpusContentRecord] = [:]
    func put(id: String, text: String) {
        records[id] = CorpusContentRecord(
            id: id, revision: 1, digest: CorpusContentDigest.digest(text), text: text,
            filedAt: Date(timeIntervalSince1970: 1_000))
    }
    func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { records[id] }
    func activeContentIDs() async throws -> [CorpusContentID] { records.keys.sorted() }
    func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
}

private final class Seen: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [CorpusRetrainingProgress] = []
    func append(_ p: CorpusRetrainingProgress) { lock.lock(); items.append(p); lock.unlock() }
    var all: [CorpusRetrainingProgress] { lock.lock(); defer { lock.unlock() }; return items }
}

@Suite("basis retrain progress reports", .serialized, .scratchDirectory)
struct CorpusRetrainingProgressTests {

    // Six documents in batches of five pin one full batch and a one-document tail.
    @Test("reports once per batch: training, re-embedding per batch, publishing")
    func reportsOncePerBatch() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let source = ProgressSource()
        for i in 0..<6 {
            await source.put(id: String(format: "doc-%04d", i), text: "progress term\(i)")
        }
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: config, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        defer { Task { await storage.close() } }
        await engine.setReembedChunkSize(5)

        let seen = Seen()
        let report = try await engine.reindex(
            now: Date(timeIntervalSince1970: 1_700_000_000),
            budget: RetrainingBudget(maxDocuments: Int.max, maxSweeps: 30)
        ) { seen.append($0) }
        #expect(report.skippedModelIDs.isEmpty)

        let shape = seen.all.map { ($0.phase, $0.done, $0.total) }
        let expected: [(RetrainingPhase, Int, Int)] = [
            (.training, 0, 6),
            (.reEmbedding, 5, 6),
            (.reEmbedding, 6, 6),
            (.publishing, 6, 6),
        ]
        #expect(shape.count == expected.count)
        for (got, want) in zip(shape, expected) {
            #expect(got.0 == want.0 && got.1 == want.1 && got.2 == want.2)
        }
        #expect(seen.all.allSatisfy { !$0.modelID.isEmpty })
        #expect(RetrainingPhase.reEmbedding.rawValue == "re-embedding")
    }

    /// `basisRetrainOwed` is a read the drain finisher asks: true before any
    /// training, false once the bases are trained on the indexed corpus, true
    /// again when the corpus has grown past the gate (max(25, 10%)) since.
    /// Fifty documents put the basis at the young-basis settle threshold
    /// (`perDocAutoRetrainStableChunkThreshold`; a basis is young below it), so
    /// the growth is not retrained inline.
    @Test("basisRetrainOwed tracks training and growth")
    func basisRetrainOwed() async throws {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        let source = ProgressSource()
        for i in 0..<50 { await source.put(id: String(format: "owed-%03d", i), text: "owed corpus row \(i) alpha beta") }
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        let engine = try await CorpusContentEngine(
            storage: storage, configuration: config, source: source,
            models: [.randomIndexing(provider: RandomIndexingProvider())])
        defer { Task { await storage.close() } }
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        #expect(try await engine.basisRetrainOwed(), "untrained: owed")
        try await engine.reindex(now: now)
        #expect(try await engine.basisRetrainOwed() == false, "trained on the indexed corpus: not owed")
        for i in 50..<74 {
            let id = String(format: "owed-%03d", i)
            await source.put(id: id, text: "owed corpus row \(i) gamma delta")
            _ = try await engine.indexContent(id: id, now: now.addingTimeInterval(Double(i)))
        }
        #expect(try await engine.basisRetrainOwed() == false, "24 new documents: under the floor of 25")
        await source.put(id: "owed-074", text: "owed corpus row 74 epsilon")
        _ = try await engine.indexContent(id: "owed-074", now: now.addingTimeInterval(74))
        #expect(try await engine.basisRetrainOwed(), "25 new documents: owed")
    }
}
