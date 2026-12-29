import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension DrainClaimGateTests {
#if DEBUG
    @Test(.scratchDirectory)
    func owedSettleRefusedByTheGateStaysOwed() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let gate = DrainClaimGateStandIn()
        let (storage, engine, documents) = try await makeDrainSettleFixture(gate: gate, now: now)
        let basisCommits = storage.observer.observe(table: "corpus_provider_basis_meta", events: [.insert, .update])
        let encoded = DrainClaimEncodedIDs()
        let settles = DrainClaimEncodedIDs()
        await engine._setBeforeSettleGate { await settles.append(["settle"]) }
        await engine.setOnEncoded { _, _, _ in
            gate.identifyCurrentWorker()
            _ = await gate.close()
            await encoded.append(["encoded"])
        }
        try await engine.mountIngestQueue()
        let sibling = try storage.configuration.queueSibling(filename: "queue.sqlite")
        let queueURL = try #require(sibling.backend.sqliteURLForShards)
        let probe = DrainLease(directory: queueURL.deletingLastPathComponent(), stream: "encode", instanceToken: "probe")
        try await enqueueDrainSettleGrowth(engine, documents, now: now)
        await gate.open()
        #expect(await encoded.waitFor(["encoded"]) != nil)
        let firstDeadline = ContinuousClock.now.advanced(by: .seconds(30))
        var depth = try await engine.ingestQueueDepth()
        while (depth.pending != 0 || depth.inFlight != 0 || probe.isHeldByOther(now: Date()))
                && ContinuousClock.now < firstDeadline {
            await Task.yield()
            depth = try await engine.ingestQueueDepth()
        }
        #expect(depth.pending == 0 && depth.inFlight == 0)
        #expect(!probe.isHeldByOther(now: Date()))
        await engine.setDrainLeaseObserver { _ in gate.refuseOnFirstObservation() }
        await gate.open()
        let secondDeadline = ContinuousClock.now.advanced(by: .seconds(30))
        while (!gate.hasRefusedOnObservation || probe.isHeldByOther(now: Date()))
                && ContinuousClock.now < secondDeadline {
            await Task.yield()
        }
        #expect(gate.hasRefusedOnObservation)
        #expect(!probe.isHeldByOther(now: Date()))
        let asks = await gate.workerAsks
        _ = try #require(await gate.waitForWorkerAsks(atLeast: asks + 3))
        #expect(await settles.ids.isEmpty)
        let basis = BasisStore(storage: storage)
        #expect(try await basis.trainedChunkCount(modelID: "random-indexing-v1", modelVersion: "1.1.0") == 3)
        await gate.open()
        #expect(await settles.waitFor(["settle"]) != nil)
        #expect(try await waitForTrainedChunkCount(6, in: basis, after: basisCommits))
        await engine.dropIngestQueue()
        await storage.close()
    }
#endif

    @Test(.scratchDirectory)
    func busyOwedSettlePausesAndSkipsThePublish() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let gate = DrainClaimGateStandIn()
        let (storage, engine, documents) = try await makeDrainSettleFixture(gate: gate, now: now, busyTimeout: 0.01)
        let encoded = DrainClaimEncodedIDs()
        await engine.setOnEncoded { _, _, _ in
            _ = await gate.close()
            await encoded.append(["encoded"])
        }
        try await engine.mountIngestQueue()
        try await enqueueDrainSettleGrowth(engine, documents, now: now)
        await gate.open()
        #expect(await encoded.waitFor(["encoded"]) != nil)
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        var depth = try await engine.ingestQueueDepth()
        while (depth.pending != 0 || depth.inFlight != 0) && ContinuousClock.now < deadline {
            await Task.yield()
            depth = try await engine.ingestQueueDepth()
        }
        #expect(depth.pending == 0 && depth.inFlight == 0)
        await engine.dropIngestQueue()
        await gate.open()
        let holder = try SQLiteStorage(configuration: storage.configuration)
        try await holder.openExisting(schema: CorpusSchemaProfile.standaloneDeclaration())
        let held = SettleGateHook()
        let holding = Task {
            defer { Task { await held.indexFinished() } }
            try await holder.transaction(isolation: .serializable) { _ in await held.hook() }
        }
        try #require(await held.waitForEntryOrFinish())
        #expect(engine.ingestDrainProgress.withLock { $0.busyFailure < $0.completed })
        let first = await engine.contentDrainPass(DrainLoopState(pendingPublish: true, settleOwedAt: now))
        #expect(first.pause == .milliseconds(50))
        #expect(first.state.pendingPublish && first.state.settleOwedAt == now)
        #expect(engine.ingestDrainProgress.withLock { $0.busyFailure == $0.completed })
        let second = await engine.contentDrainPass(first.state)
        #expect(second.pause == .milliseconds(100))
        #expect(second.state.pendingPublish && second.state.settleOwedAt == now)
        #expect(engine.ingestDrainProgress.withLock { $0.busyFailure == $0.completed })
        await held.release()
        try await holding.value
        let final = await engine.contentDrainPass(second.state)
        #expect(!final.state.pendingPublish && final.state.settleOwedAt == nil)
        #expect(try await BasisStore(storage: storage).trainedChunkCount(
            modelID: "random-indexing-v1", modelVersion: "1.1.0") == 6)
        await holder.close()
        await storage.close()
    }

    @Test(.scratchDirectory)
    func nonBusyOwedSettleErrorClearsAndSkipsThePublish() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let gate = DrainClaimGateStandIn()
        let (storage, engine, documents) = try await makeDrainSettleFixture(gate: gate, now: now)
        let encoded = DrainClaimEncodedIDs()
        await engine.setOnEncoded { _, _, _ in
            _ = await gate.close()
            await encoded.append(["encoded"])
        }
        try await engine.mountIngestQueue()
        try await enqueueDrainSettleGrowth(engine, documents, now: now)
        await gate.open()
        #expect(await encoded.waitFor(["encoded"]) != nil)
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        var depth = try await engine.ingestQueueDepth()
        while (depth.pending != 0 || depth.inFlight != 0) && ContinuousClock.now < deadline {
            await Task.yield()
            depth = try await engine.ingestQueueDepth()
        }
        #expect(depth.pending == 0 && depth.inFlight == 0)
        await engine.dropIngestQueue()
        await engine._armTrainFault(beforeCommitModelID: "random-indexing-v1")
        await gate.open()
        let progressBefore = engine.ingestDrainProgress.withLock { $0 }
        #expect(progressBefore.busyFailure < progressBefore.completed)
        let initial = DrainLoopState(pendingPublish: true, settleOwedAt: now, busyBackoff: .milliseconds(100))
        let result = await engine.contentDrainPass(initial)
        #expect(result.pause == .milliseconds(15))
        #expect(result.state.pendingPublish)
        #expect(result.state.settleOwedAt == nil)
        #expect(result.state.busyBackoff == nil)
        let progressAfter = engine.ingestDrainProgress.withLock { $0 }
        #expect(progressAfter.busyFailure == progressBefore.busyFailure)
        #expect(progressAfter.completed == progressBefore.completed)
        #expect(try await BasisStore(storage: storage).trainedChunkCount(
            modelID: "random-indexing-v1", modelVersion: "1.1.0") == 3)
        await storage.close()
    }

    @Test(.scratchDirectory)
    func passGateContentionKeepsTheSettleOwed() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let gate = DrainClaimGateStandIn()
        let (storage, engine, documents) = try await makeDrainSettleFixture(gate: gate, now: now)
        let held = SettleGateHook()
        let passEntered = DrainClaimEncodedIDs()
        let encoded = DrainClaimEncodedIDs()
        let settles = DrainClaimEncodedIDs()
        await engine._setBeforeReindexPublish {
            await passEntered.append(["pass"])
            await held.hook()
        }
        let pass = Task { try await engine.reindex(now: now) }
        guard await passEntered.waitFor(["pass"]) != nil else {
            Issue.record("reindex did not reach its publish hook")
            await held.release()
            _ = await pass.result
            await storage.close()
            return
        }
        await engine._setBeforeSettleGate { await settles.append(["settle"]) }
        await engine.setOnEncoded { _, _, _ in
            gate.identifyCurrentWorker()
            _ = await gate.close()
            await encoded.append(["encoded"])
        }
        try await engine.mountIngestQueue()
        try await enqueueDrainSettleGrowth(engine, documents, now: now)
        await gate.open()
        #expect(await encoded.waitFor(["encoded"]) != nil)
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        var depth = try await engine.ingestQueueDepth()
        while (depth.pending != 0 || depth.inFlight != 0) && ContinuousClock.now < deadline {
            await Task.yield()
            depth = try await engine.ingestQueueDepth()
        }
        #expect(depth.pending == 0 && depth.inFlight == 0)
        await gate.open()
        let settleDeadline = ContinuousClock.now.advanced(by: .seconds(30))
        while await settles.ids.count < 2 && ContinuousClock.now < settleDeadline {
            await Task.yield()
        }
        #expect(await settles.ids.count >= 2)
        await held.release()
        try await pass.value
        await engine.dropIngestQueue()
        await storage.close()
    }

    @Test(.scratchDirectory)
    func nonBusySettleErrorClearsTheOwedSettleOnce() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let gate = DrainClaimGateStandIn()
        let (storage, engine, documents) = try await makeDrainSettleFixture(gate: gate, now: now)
        let encoded = DrainClaimEncodedIDs()
        let settles = DrainClaimEncodedIDs()
        await engine._setBeforeSettleGate { await settles.append(["settle"]) }
        await engine.setOnEncoded { _, _, _ in
            gate.identifyCurrentWorker()
            _ = await gate.close()
            await encoded.append(["encoded"])
        }
        try await engine.mountIngestQueue()
        try await enqueueDrainSettleGrowth(engine, documents, now: now)
        await gate.open()
        #expect(await encoded.waitFor(["encoded"]) != nil)
        let deadline = ContinuousClock.now.advanced(by: .seconds(30))
        var depth = try await engine.ingestQueueDepth()
        while (depth.pending != 0 || depth.inFlight != 0) && ContinuousClock.now < deadline {
            await Task.yield()
            depth = try await engine.ingestQueueDepth()
        }
        #expect(depth.pending == 0 && depth.inFlight == 0)
        await engine._armTrainFault(beforeCommitModelID: "random-indexing-v1")
        await gate.open()
        #expect(await settles.waitFor(["settle"]) != nil)
        let asks = await gate.workerAsks
        _ = try #require(await gate.waitForWorkerAsks(atLeast: asks + 10))
        #expect(await settles.ids.count == 1)
        #expect(try await BasisStore(storage: storage).trainedChunkCount(
            modelID: "random-indexing-v1", modelVersion: "1.1.0") == 3)
        await engine.dropIngestQueue()
        await storage.close()
    }
}
