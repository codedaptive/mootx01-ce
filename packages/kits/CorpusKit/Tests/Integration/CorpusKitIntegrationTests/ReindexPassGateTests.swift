import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

@Suite(.scratchDirectory)
struct ReindexPassGateTests {
    @Test func settleSkipsWhileReindexPassHeld() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let model = "random-indexing-v1"
        let (storage, engine, documents, generation, record) = try await makeReindexPassGateFixture(now: now, model: model)
        let basisStore = BasisStore(storage: storage)
        let beforeLoaded = try await basisStore.load(modelID: model, modelVersion: "1.1.0")
        let pass = Task {
            do {
                try await engine.reindex(now: now)
                await record.finishedFirst()
            } catch {
                await record.finishedFirst()
                throw error
            }
        }
        while true {
            let order = await record.order
            let finished = await record.firstFinished
            if !order.isEmpty || finished { break }
            await Task.yield()
        }
        let entered = await !record.order.isEmpty
        let indexed = Task {
            do {
                try await documents.put("harbour ferry lantern galaxy planet astronomy telescope stars", id: "d", now: now)
                try await engine.indexContent(id: "d", now: now)
                let settled = try await engine.settleYoungBasisIfGrown(now: now, requireIdleInFlight: false)
                await record.finished()
                return settled
            } catch {
                await record.finished()
                throw error
            }
        }
        while true {
            let finished = await record.secondFinished
            let waiters = await engine._reindexPassWaiterCount
            if finished || waiters != 0 { break }
            await Task.yield()
        }
        let finishedBeforeRelease = await record.secondFinished
        let waitersAtExit = await engine._reindexPassWaiterCount
        let during = try? await basisStore.load(modelID: model, modelVersion: "1.1.0")
        let count = try? await engine.indexedContentIDs().count
        await record.release()
        let result = await pass.result
        let indexedResult = await indexed.result
        let before = try #require(beforeLoaded)
        #expect(before.trainedChunkCount == 3 && before.trainedChunkCount < 50)
        #expect(entered, "first pass must enter its publish hook")
        #expect(finishedBeforeRelease)
        #expect(waitersAtExit == 0)
        #expect((try? indexedResult.get()) == false)
        #expect(during == before)
        #expect(count == 4 && before.trainedChunkCount < (count ?? 0))
        #expect((try? result.get()) != nil)
        #expect(try await engine.vectorStore.servingGeneration(for: model) == generation + 1)
        let after = try #require(try await basisStore.load(modelID: model, modelVersion: "1.1.0"))
        #expect(after.trainedChunkCount == 3, "the held reindex trained before the fourth document was added")
        #expect(after.trainedChunkCount < (try await engine.indexedContentIDs().count))
        #expect(try await engine.settleYoungBasisIfGrown(now: now, requireIdleInFlight: false))
        let settledBasis = try #require(try await basisStore.load(modelID: model, modelVersion: "1.1.0"))
        #expect(settledBasis.trainedChunkCount == 4)
        #expect(try await engine.vectorStore.servingGeneration(for: model) == generation + 2)
        await storage.close()
    }

    @Test func reindexWaitsForHeldPass() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let model = "random-indexing-v1"
        let (storage, engine, _, generation, record) = try await makeReindexPassGateFixture(now: now, model: model)
        let pass1 = Task {
            do {
                let report = try await engine.reindex(now: now, budget: .unbounded, laneScope: .all, progress: nil)
                await record.finishedFirst()
                return report
            } catch {
                await record.finishedFirst()
                throw error
            }
        }
        while true {
            let order = await record.order
            let finished = await record.firstFinished
            if !order.isEmpty || finished { break }
            await Task.yield()
        }
        let entered = await !record.order.isEmpty
        let pass2 = Task {
            let result: Result<Void, any Error>
            do {
                try await engine.reindex(now: now)
                result = .success(())
            } catch {
                result = .failure(error)
            }
            await record.finished()
            return result
        }
        while true {
            let waiters = await engine._reindexPassWaiterCount
            let order = await record.order
            let finished = await record.secondFinished
            if waiters != 0 || order.count > 1 || finished { break }
            await Task.yield()
        }
        let waiters = await engine._reindexPassWaiterCount
        let beforeRelease = await record.order
        await record.release()
        let result1 = await pass1.result
        let remainingWaiters = await engine._reindexPassWaiterCount
        #expect(entered, "first pass must enter its publish hook")
        #expect(waiters == 1)
        #expect(beforeRelease == ["pass1 publish hook"])
        #expect((try? result1.get()) != nil)
        #expect(remainingWaiters == 0, "the released pass must resume its waiter")
        guard remainingWaiters == 0 else { return }
        let result2 = await pass2.value
        #expect((try? result2.get()) != nil)
        #expect(await record.order == ["pass1 publish hook", "release pass1", "pass2 publish hook"])
        #expect(try await engine.vectorStore.servingGeneration(for: model) == generation + 2)
        await storage.close()
    }
}
