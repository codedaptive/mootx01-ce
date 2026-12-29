import Foundation
import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import CorpusKit

@Suite(.serialized) struct BM25RebuildDutyStoreTests {
    @Test(arguments: [false, true])
    func droppedStoreBuildsOnGrantedQuery(cannotApply: Bool) async throws {
        let storage = try await InvertedIndexStoreLedgerTests().memoryStorage()
        let ledger = ResidentMemoryLedger(budget: .bytes(4096), physicalMemoryBytes: 8192)
        let store = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        let fresh = InvertedIndexStore(storage: storage, residentMemoryLedger: ResidentMemoryLedger(
            budget: .bytes(4096), physicalMemoryBytes: 8192))
        try await store.index(itemID: "a", tokens: ["red", "blue"])
        try await store.index(itemID: "b", tokens: ["blue"])
        _ = try await store.topK(queryTerms: ["blue"], k: 10)
        if cannotApply {
            await store.beginWrites()
            let change = try await storage.transaction(isolation: .serializable) { txn in
                try await store.index(itemID: "c", tokens: ["blue", "green"], into: txn.rowStore)
            }
            await store.commitWrites([KeywordPostingsChange(
                itemID: change.itemID, termFrequencies: change.termFrequencies,
                length: change.length, priorTerms: nil, countsDelta: change.countsDelta)])
            #expect(await store.residency == .nonResident(.dropAwaitingRebuild))
        } else {
            ledger.configure(budget: .bytes(ledger.reservedBytes), physicalMemoryBytes: 8192)
            try await store.index(itemID: "c", tokens: ["blue", "green"])
            #expect(await store.residency == .nonResident(.ledgerRefusal))
        }
        #expect(await store.resident == nil)
        let expected = try await fresh.topK(queryTerms: ["blue", "green"], k: 10)
        ledger.configure(budget: .bytes(4096), physicalMemoryBytes: 8192)
        #expect(try await store.topK(queryTerms: ["blue", "green"], k: 10) == expected)
        #expect(await store.residency == .resident)
        #expect(await store.resident != nil)
        #expect(ledger.reservedBytes == 732)
        let refusals = ledger.refusalCount
        ledger.configure(budget: .bytes(0), physicalMemoryBytes: 8192)
        #expect(try await store.topK(queryTerms: ["blue", "green"], k: 10) == expected)
        #expect(ledger.reservedBytes == 732)
        #expect(ledger.refusalCount == refusals)
        #expect(await store.residency == .resident)
        await storage.close()
    }

    @Test(arguments: [false, true])
    func countsSurviveDrop(cannotApply: Bool) async throws {
        let storage = try await InvertedIndexStoreLedgerTests().memoryStorage()
        let ledger = ResidentMemoryLedger(budget: .bytes(4096), physicalMemoryBytes: 8192)
        let store = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        try await store.index(itemID: "a", tokens: ["red", "blue"])
        try await store.index(itemID: "b", tokens: ["blue"])
        _ = try await store.topK(queryTerms: ["blue"], k: 10)
        if cannotApply {
            await store.beginWrites()
            let change = try await storage.transaction(isolation: .serializable) { txn in
                try await store.index(itemID: "c", tokens: ["blue", "green"], into: txn.rowStore)
            }
            await store.commitWrites([KeywordPostingsChange(
                itemID: change.itemID, termFrequencies: change.termFrequencies,
                length: change.length, priorTerms: nil, countsDelta: change.countsDelta)])
            #expect(await store.residency == .nonResident(.dropAwaitingRebuild))
        } else {
            ledger.configure(budget: .bytes(ledger.reservedBytes), physicalMemoryBytes: 8192)
            try await store.index(itemID: "c", tokens: ["blue", "green"])
            #expect(await store.residency == .nonResident(.ledgerRefusal))
            #expect(ledger.reservedBytes(owner: await store.ledgerOwner) == 0)
        }
        #expect(await store.resident == nil)
        #expect(await store.counts == KeywordCorpusCounts(documents: 3, totalLength: 5, postings: 5, distinctTerms: 3))
        await storage.close()
    }

    @Test func overlappingSessionsKeepCountsAfterDrop() async throws {
        let storage = try await InvertedIndexStoreLedgerTests().memoryStorage()
        let ledger = ResidentMemoryLedger(budget: .bytes(4096), physicalMemoryBytes: 8192)
        let store = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        try await store.index(itemID: "base", tokens: ["red"])
        _ = try await store.topK(queryTerms: ["red"], k: 10)
        await store.beginWrites()
        let first = try await storage.transaction(isolation: .serializable) { txn in
            try await store.index(itemID: "a", tokens: ["alpha"], into: txn.rowStore)
        }
        await store.beginWrites()
        let second = try await storage.transaction(isolation: .serializable) { txn in
            try await store.index(itemID: "b", tokens: ["beta"], into: txn.rowStore)
        }
        await store.commitWrites([KeywordPostingsChange(
            itemID: second.itemID, termFrequencies: second.termFrequencies,
            length: second.length, priorTerms: nil, countsDelta: second.countsDelta)])
        #expect(await store.resident == nil)
        await store.commitWrites([first])
        #expect(await store.counts == KeywordCorpusCounts(documents: 3, totalLength: 3, postings: 3, distinctTerms: 3))
        await storage.close()
    }

    @Test(arguments: [
        (true, false, true, KeywordIndexResidency.nonResident(.diskBacked)),
        (false, true, true, KeywordIndexResidency.nonResident(.ledgerRefusal)),
        (false, true, false, KeywordIndexResidency.nonResident(.dropAwaitingRebuild)),
        (false, false, false, KeywordIndexResidency.resident)
    ])
    func residencyPrecedence(disk: Bool, drop: Bool, refuse: Bool, expected: KeywordIndexResidency) async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory, residencyHint: disk ? .diskBacked : .ramResident))
        try await storage.open(schema: InvertedIndexStore.schemaDeclaration)
        let ledger = ResidentMemoryLedger(budget: .bytes(disk ? 0 : 4096), physicalMemoryBytes: 8192)
        let store = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        try await store.index(itemID: "a", tokens: ["red"])
        _ = try await store.topK(queryTerms: ["red"], k: 10)
        if drop {
            await store.beginWrites()
            let change = try await storage.transaction(isolation: .serializable) { txn in
                try await store.index(itemID: "a", tokens: ["red"], into: txn.rowStore)
            }
            await store.commitWrites([KeywordPostingsChange(
                itemID: change.itemID, termFrequencies: change.termFrequencies,
                length: change.length, priorTerms: ["wrong"], countsDelta: change.countsDelta)])
        }
        if refuse && !disk {
            ledger.configure(budget: .bytes(0), physicalMemoryBytes: 8192)
            #expect(try await store.runRebuildDuty { true } == .refused)
        }
        #expect(await store.residency == expected)
        if disk { #expect(ledger.refusalCount == 0) }
        await storage.close()
    }

    @Test(arguments: [false, true])
    func deleteAllWithSessions(otherSessionOpen: Bool) async throws {
        let storage = try await InvertedIndexStoreLedgerTests().memoryStorage()
        let ledger = ResidentMemoryLedger(budget: .bytes(4096), physicalMemoryBytes: 8192)
        let store = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        try await store.index(itemID: "a", tokens: ["red"])
        _ = try await store.topK(queryTerms: ["red"], k: 10)
        if otherSessionOpen { await store.beginWrites() }
        try await store.deleteAll()
        if otherSessionOpen {
            #expect(await store.counts == nil)
            #expect(await store.resident == nil)
            await store.abandonWrites()
        } else {
            #expect(await store.counts == .zero)
            #expect(await store.resident != nil)
            #expect(await store.residency == .resident)
        }
        await storage.close()
    }
}
