import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

@Suite(.scratchDirectory)
struct SettleGateRecheckTests {
    @Test func settleRechecksStabilityAfterGate() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let model = "random-indexing-v1"
        let (storage, engine, documents, _, _) = try await makeReindexPassGateFixture(now: now, model: model)
        await engine._setBeforeReindexPublish(nil)
        let store = BasisStore(storage: storage)
        let initial = try await store.load(modelID: model, modelVersion: "1.1.0")
        try await documents.put("harbour lantern galaxy telescope stars", id: "d", now: now)
        let hook = SettleGateHook()
        await engine._setBeforeSettleGate { await hook.hook() }
        let indexed = Task {
            do {
                try await engine.indexContent(id: "d", now: now)
                await hook.indexFinished()
            } catch {
                await hook.indexFinished()
                throw error
            }
        }
        let entered = await hook.waitForEntryOrFinish()
        let published: Result<(Int64, PersistedBasis?), any Error>
        do {
            if entered {
                for i in 0..<50 {
                    try await documents.put("orchard river forest unique\(i)", id: "extra-\(i)", now: now)
                }
                try await engine.reindex(now: now)
            }
            published = .success((try await engine.vectorStore.servingGeneration(for: model),
                                  try await store.load(modelID: model, modelVersion: "1.1.0")))
        } catch {
            published = .failure(error)
        }
        await hook.release()
        let indexResult = await indexed.result
        #expect(initial?.trainedChunkCount == 3)
        #expect(entered, "indexing must enter the settle gate hook")
        #expect((try? indexResult.get()) != nil, "indexing must succeed")
        let (generation, stableLoaded) = try published.get()
        let stable = try #require(stableLoaded)
        #expect(generation == 2)
        #expect(stable.trainedChunkCount >= 50)
        #expect(try await engine.vectorStore.servingGeneration(for: model) == generation,
                "settle must not publish another generation after the basis became stable")
        let after = try #require(try await store.load(modelID: model, modelVersion: "1.1.0"))
        #expect(after == stable)
        await storage.close()
    }
}
