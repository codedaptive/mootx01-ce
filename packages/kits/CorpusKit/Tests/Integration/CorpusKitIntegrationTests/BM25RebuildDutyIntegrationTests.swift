import PersistenceKit
import QueueKit
import Testing
@testable import CorpusKit

@Suite(.serialized) struct BM25RebuildDutyIntegrationTests {
    #if DEBUG
    @Test(.timeLimit(.minutes(1)))
    func heldBuildAnswersAndRetainsConcurrentWrite() async throws {
        let (storage, store, ledger, queue, gate, duty) = try await fixture()
        let owner = await store.ledgerOwner
        let residentBytes = ledger.reservedBytes(owner: owner)
        #expect(await store.resident?.passesRebuildBound == true)
        let fresh = InvertedIndexStore(storage: storage, residentMemoryLedger: ResidentMemoryLedger(
            budget: .bytes(4_000_000), physicalMemoryBytes: 8_000_000))
        let before = try await fresh.topK(queryTerms: ["common", "red"], k: 10)
        while try await queue.pendingCount(stream: bm25RebuildStream) == 0 { await Task.yield() }
        await gate.holdBuild()
        duty.start()
        await gate.waitForHold()
        #expect(try await queue.inFlightCount(stream: bm25RebuildStream) == 1)
        #expect(ledger.reservedBytes(owner: owner) == residentBytes + 123_504)
        #expect(try await store.topK(queryTerms: ["common", "red"], k: 10) == before)
        async let write: Void = store.index(itemID: "during", tokens: ["common", "red", "red"])
        await gate.releaseBuild(continueBuild: true)
        try await write
        try await queue.awaitDrain(stream: bm25RebuildStream)
        #expect(await store.resident?.passesRebuildBound == false)
        let after = InvertedIndexStore(storage: storage, residentMemoryLedger: ResidentMemoryLedger(
            budget: .bytes(4_000_000), physicalMemoryBytes: 8_000_000))
        for terms in [["common", "red"], ["blue"], ["red"]] {
            #expect(try await store.topK(queryTerms: terms, k: 10) == after.topK(queryTerms: terms, k: 10))
        }
        await duty.stop()
        await storage.close()
    }
    #endif

    @Test(.timeLimit(.minutes(1)), arguments: [(false, false), (true, false), (false, true)])
    func closedGateLeavesTheJobPending(drop: Bool, coldRefused: Bool) async throws {
        let (storage, store, ledger, queue, gate, duty) = try await fixture(open: false, drop: drop, coldRefused: coldRefused)
        let owner = await store.ledgerOwner
        let residentBytes = ledger.reservedBytes(owner: owner)
        let before = try await store.topK(queryTerms: ["common", "red"], k: 10)
        if coldRefused {
            #expect(before.map(\.itemID) == ["base"])
            #expect(residentBytes == 0)
            #expect(ledger.reservedBytes(owner: owner) == 0)
            #expect(await store.resident == nil)
            await duty.stop()
            #expect(try await queue.pendingCount(stream: bm25RebuildStream) == 1)
            await storage.close()
            return
        }
        while try await queue.pendingCount(stream: bm25RebuildStream) == 0 { await Task.yield() }
        duty.start()
        await gate.waitForAsk(1)
        #expect(try await queue.pendingCount(stream: bm25RebuildStream) == 1)
        #expect(try await queue.inFlightCount(stream: bm25RebuildStream) == 0)
        #expect(ledger.reservedBytes(owner: owner) == residentBytes)
        if drop || coldRefused {
            #expect(await store.resident == nil)
            if drop { #expect(await store.residency == .nonResident(.dropAwaitingRebuild)) }
        } else {
            #expect(await store.resident?.passesRebuildBound == true)
        }
        #expect(try await store.topK(queryTerms: ["common", "red"], k: 10) == before)
        await duty.stop()
        await storage.close()
    }

    @Test(.timeLimit(.minutes(1)), arguments: [false, true])
    func mountedDutyRestoresDroppedIndex(mounted: Bool) async throws {
        let gate = DrainClaimGateStandIn()
        let (storage, engine) = try await contentEngine(gate: gate)
        let store = await engine.invertedIndex
        try await store.index(itemID: "a", tokens: ["red"])
        _ = try await store.topK(queryTerms: ["red"], k: 10)
        if mounted { try await engine.mountIngestQueue() }
        await store.beginWrites()
        let change = try await storage.transaction(isolation: .serializable) { txn in
            try await store.index(itemID: "a", tokens: ["red"], into: txn.rowStore)
        }
        await store.commitWrites([KeywordPostingsChange(
            itemID: change.itemID, termFrequencies: change.termFrequencies,
            length: change.length, priorTerms: ["wrong"], countsDelta: change.countsDelta)])
        #expect(await engine.keywordIndexResidency == .nonResident(.dropAwaitingRebuild))
        #expect(try await store.topK(queryTerms: ["red"], k: 10).map(\.itemID) == ["a"])
        if mounted {
            #expect(await engine.keywordIndexResidency == .nonResident(.dropAwaitingRebuild))
            let queue = try #require(await engine.ingestQueue)
            while try await queue.pendingCount(stream: bm25RebuildStream) == 0 { await Task.yield() }
            await gate.open()
            try await queue.awaitDrain(stream: bm25RebuildStream)
            #expect(await engine.keywordIndexResidency == .resident)
            await engine.dropIngestQueue()
        } else {
            #expect(await engine.keywordIndexResidency == .resident)
            #expect(await store.resident != nil)
            #expect(await engine.ingestQueue == nil)
        }
        await storage.close()
    }

    #if DEBUG
    @Test(.timeLimit(.minutes(1)))
    func giveWayReleasesAndNextPassSwaps() async throws {
        let (storage, store, ledger, queue, gate, duty) = try await fixture()
        let owner = await store.ledgerOwner
        let residentBytes = ledger.reservedBytes(owner: owner)
        while try await queue.pendingCount(stream: bm25RebuildStream) == 0 { await Task.yield() }
        await gate.holdBuild()
        duty.start()
        await gate.waitForHold()
        await gate.releaseBuild(continueBuild: false)
        await gate.waitForAsk(4)
        #expect(ledger.reservedBytes(owner: owner) == residentBytes)
        #expect(await store.resident?.passesRebuildBound == true)
        #expect(try await queue.pendingCount(stream: bm25RebuildStream) == 1)
        #expect(try await queue.inFlightCount(stream: bm25RebuildStream) == 0)
        #expect(try await queue.completed(streamID: bm25RebuildStream).isEmpty)
        await gate.reopen()
        try await queue.awaitDrain(stream: bm25RebuildStream)
        #expect(await store.resident?.passesRebuildBound == false)
        await duty.stop()
        await storage.close()
    }
    #endif
}
