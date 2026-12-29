import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

private actor TrainSettleObservation {
    var train: Task<[String: String], any Error>?
    var finished = false
    var waited = false
    var countDuring: Int?

    func setTrain(_ task: Task<[String: String], any Error>) { train = task }
    func markFinished() { finished = true }
    func record(waited: Bool, count: Int?) {
        self.waited = waited
        countDuring = count
    }
}

@Suite(.scratchDirectory)
struct TrainSettleGateTests {
    @Test func trainWaitsForSettleGate() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let model = "random-indexing-v1"
        let (storage, engine, documents, _, _) = try await makeReindexPassGateFixture(now: now, model: model)
        let store = BasisStore(storage: storage)
        let observation = TrainSettleObservation()
        await engine._setBeforeReindexPublish {
            for i in 0..<50 {
                try await documents.put("orchard river forest unique\(i)", id: "extra-\(i)", now: now)
            }
            let train = Task {
                do {
                    let digests = try await engine.trainTrainableSlots(now: now, force: true)
                    await observation.markFinished()
                    return digests
                } catch {
                    await observation.markFinished()
                    throw error
                }
            }
            await observation.setTrain(train)
            while true {
                let waiters = await engine._reindexPassWaiterCount
                let finished = await observation.finished
                if waiters != 0 || finished {
                    let basis = try await store.load(modelID: model, modelVersion: "1.1.0")
                    await observation.record(waited: waiters != 0, count: basis?.trainedChunkCount)
                    break
                }
                await Task.yield()
            }
        }

        try await documents.put("harbour lantern galaxy telescope stars", id: "d", now: now)
        let indexed = try await engine.indexContent(id: "d", now: now)
        let train = try #require(await observation.train)
        let trainResult = await train.result
        #expect(indexed)
        #expect(await observation.waited, "the direct train must wait for the settle's gate")
        #expect(await observation.countDuring == 3, "the persisted basis stays young until the pass publishes")
        #expect((try? trainResult.get()[model]) != nil, "the waiting train must succeed")
        let after = try #require(try await store.load(modelID: model, modelVersion: "1.1.0"))
        #expect(after.trainedChunkCount == 54)
        // Only the settle publishes a vector generation; direct training publishes no generation.
        #expect(try await engine.vectorStore.servingGeneration(for: model) == 2)
        await storage.close()
    }
}
