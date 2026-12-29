import CorpusKitProviders
import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

@Suite(.scratchDirectory)
struct FirstIngestGateTests {
    @Test func firstIngestWaitsForHeldPass() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let model = "lsa-v1"
        let (storage, engine, documents) = try await grownYoungWithUntrainedFixture(now: now, indexUnit: .wholeContent)
        let record = PassHookRecord()
        await engine._setBeforeReindexPublish { await record.hook() }
        let pass = Task {
            do {
                _ = try await engine.indexContent(id: "initial-0", now: now)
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
        try await documents.put("harbour lantern telescope orchard", id: "first", now: now)
        let ingest = Task {
            do {
                let indexed = try await engine.indexContent(id: "first", now: now)
                await record.finished()
                return indexed
            } catch {
                await record.finished()
                throw error
            }
        }
        while true {
            let waiters = await engine._reindexPassWaiterCount
            let finished = await record.secondFinished
            if waiters != 0 || finished { break }
            await Task.yield()
        }
        let waiters = await engine._reindexPassWaiterCount
        let finished = await record.secondFinished
        await record.release()
        let passResult = await pass.result
        let ingestResult = await ingest.result
        #expect(entered, "the settle must reach the publish hook")
        #expect(waiters == 1, "first ingest must wait for the pass gate")
        #expect(!finished, "first ingest must not finish while the pass holds the gate")
        #expect((try? passResult.get()) != nil)
        #expect((try? ingestResult.get()) == true)
        let basis = try #require(try await BasisStore(storage: storage).load(modelID: model, modelVersion: "1.1.0"))
        #expect(basis.trainedChunkCount == 5)
        await storage.close()
    }
}
