import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
@testable import CorpusKit

actor RebuildDutyGate: QueueClaimGate {
    private var asks = 0
    private var open: Bool
    private var armed = false
    private var held: CheckedContinuation<Void, Never>?
    private var holdWaiters: [CheckedContinuation<Void, Never>] = []
    private var waiters: [(Int, CheckedContinuation<Void, Never>)] = []

    init(open: Bool) {
        self.open = open
    }

    func mayClaim() -> Bool {
        asks += 1
        let ready = waiters.filter { asks >= $0.0 }
        waiters.removeAll { asks >= $0.0 }
        for (_, waiter) in ready { waiter.resume() }
        return open
    }

    func holdBuild() { armed = true }

    func hold() async {
        guard armed else { return }
        armed = false
        await withCheckedContinuation { continuation in
            held = continuation
            for waiter in holdWaiters { waiter.resume() }
            holdWaiters.removeAll()
        }
    }

    func waitForHold() async {
        if held != nil { return }
        await withCheckedContinuation { holdWaiters.append($0) }
    }

    func waitForAsk(_ count: Int) async {
        if asks >= count { return }
        await withCheckedContinuation { waiters.append((count, $0)) }
    }

    func releaseBuild(continueBuild: Bool) {
        open = continueBuild
        held?.resume()
        held = nil
    }

    func reopen() { open = true }
}

extension BM25RebuildDutyIntegrationTests {
    func contentEngine(gate: DrainClaimGateStandIn) async throws -> (InMemoryStorage, CorpusContentEngine) {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await migrateStandaloneProfile(storage)
        let documents = CorpusDocumentStore(storage: storage)
        let engine = try await CorpusContentEngine(
            storage: storage,
            configuration: CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent),
            source: documents, models: [.deterministic], claimGate: gate)
        return (storage, engine)
    }

    func fixture(open: Bool = true, drop: Bool = false, coldRefused: Bool = false) async throws -> (InMemoryStorage, InvertedIndexStore, ResidentMemoryLedger, QueueKit, RebuildDutyGate, BM25RebuildDuty) {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: InvertedIndexStore.schemaDeclaration)
        let queueStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await PersistenceKitBackend.openSchema(on: queueStorage)
        let queue = QueueKit(backend: PersistenceKitBackend(storage: queueStorage))
        let ledger = ResidentMemoryLedger(budget: .bytes(coldRefused ? 0 : 4_000_000), physicalMemoryBytes: 8_000_000)
        let store = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        try await store.index(itemID: "base", tokens: ["common", "red"])
        let gate = RebuildDutyGate(open: open)
        #if DEBUG
        await store.setAsideBuildHold { await gate.hold() }
        #endif
        let duty = BM25RebuildDuty(queue: queue, gate: gate, store: store)
        await store.setRebuildScheduler(duty)
        if coldRefused { duty.start() }
        _ = try await store.topK(queryTerms: ["common"], k: 10)
        if coldRefused {
            ledger.configure(budget: .bytes(4_000_000), physicalMemoryBytes: 8_000_000)
        } else if drop {
            await store.beginWrites()
            let change = try await storage.transaction(isolation: .serializable) { txn in
                try await store.index(itemID: "base", tokens: ["common", "red"], into: txn.rowStore)
            }
            await store.commitWrites([KeywordPostingsChange(
                itemID: change.itemID, termFrequencies: change.termFrequencies,
                length: change.length, priorTerms: ["wrong"], countsDelta: change.countsDelta)])
        } else {
            for n in 0..<1025 {
                try await store.index(itemID: "item-\(n)", tokens: ["common", n.isMultiple(of: 2) ? "red" : "blue"])
            }
        }
        return (storage, store, ledger, queue, gate, duty)
    }
}
