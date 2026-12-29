import CorpusKitProviders
import CorpusKitTestSupport
import CorpusKitWholeRecordDense
import Foundation
import Testing
@testable import CorpusKit

@Suite(.scratchDirectory)
struct BasisPublicationBusyTests {
    @Test func basisPublicationBusyKeepsServingBasis() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try await runBlockingTestWork { try makeScratchStorage() }
            let now = Date(timeIntervalSince1970: 1_700_000_000)
            let model = "random-indexing-v1"
            let records = (0..<50).map { index in
                let text = index.isMultiple(of: 2)
                    ? "harbor river lantern cargo term\(index)"
                    : "meadow orchard garden forest term\(index)"
                return CorpusContentRecord(
                    id: "doc-\(index)", revision: 1, digest: CorpusContentDigest.digest(text),
                    text: text, filedAt: now)
            }
            let source = DenseTestSource(records)
            let configuration = try CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent)
            let engine = try await CorpusContentEngine(
                storage: storage, configuration: configuration, source: source,
                models: [.randomIndexing(provider: RandomIndexingProvider())])
            try await engine.reindex(now: now)
            let vectors = await engine.vectorStore
            let generation = try await vectors.servingGeneration(for: model)
            try #require(generation == 1)
            let old = try #require(await engine.embedQueryPerSignal("harbor lantern")[model])
            let basisStore = BasisStore(storage: storage)
            let oldBasis = try #require(try await basisStore.load(modelID: model, modelVersion: "1.1.0"))

            let start = Latch()
            let release = Latch()
            let (entered, signal) = AsyncStream<Result<Void, any Error>>.makeStream()
            let holder = Task {
                await start.wait()
                do {
                    try await vectors.withShadowMutationTransaction { _ in
                        signal.yield(.success(()))
                        await release.wait()
                    }
                } catch {
                    signal.yield(.failure(error))
                    throw error
                }
            }
            await engine._setBeforeReindexPublish {
                await start.open()
                for await result in entered {
                    try result.get()
                    return
                }
            }
            await #expect(throws: CorpusKitError.storeUnavailable(
                "reindex publish refused: the shadow mutation boundary stayed busy for 5 attempts")) {
                try await engine.reindex(now: now.addingTimeInterval(1))
            }
            await release.open()
            try await holder.value

            #expect(try await basisStore.load(modelID: model, modelVersion: "1.1.0") == oldBasis)
            #expect(try await vectors.servingGeneration(for: model) == generation)
            let current = try #require(await engine.embedQueryPerSignal("harbor lantern")[model])
            #expect(current == old)
            await storage.close()
        }
    }
}
