import Testing
import PersistenceKit
import PersistenceKitInMemory
@testable import CorpusKit

@Suite(.serialized) struct InvertedIndexStoreLedgerTests {
    @Test func reservationAndDeleteAll() async throws {
        let storage = try await memoryStorage()
        let ledger = ResidentMemoryLedger(budget: .bytes(4096), physicalMemoryBytes: 8192)
        let store = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        try await store.index(itemID: "a", tokens: ["red", "blue"])
        try await store.index(itemID: "b", tokens: ["blue"])
        try await store.index(itemID: "c", tokens: ["green"])
        #expect(try await store.topK(queryTerms: ["blue"], k: 10).map(\.itemID) == ["b", "a"])
        #expect(ledger.reservedBytes == 720)
        try await store.deleteAll()
        #expect(ledger.reservedBytes == 0)
        #expect(await store.counts == .zero)
        await storage.close()
    }

    @Test(arguments: [
        (4096, true, KeywordIndexResidency.resident),
        (0, false, .nonResident(.ledgerRefusal))
    ])
    func clearAllAfterRefusedColdBuild(row: (budget: Int, resident: Bool, residency: KeywordIndexResidency)) async throws {
        let storage = try await memoryStorage()
        let ledger = ResidentMemoryLedger(budget: .bytes(4096), physicalMemoryBytes: 8192)
        // A foreign charge puts even the empty index's zero-byte request over budget.
        #expect(ledger.reserve(owner: "other", key: "foreign", bytes: 1))
        ledger.configure(budget: .bytes(0), physicalMemoryBytes: 8192)
        let store = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        try await store.index(itemID: "a", tokens: ["red", "blue"])
        try await store.index(itemID: "b", tokens: ["blue"])
        try await store.index(itemID: "c", tokens: ["green"])
        _ = try await store.topK(queryTerms: ["blue"], k: 10)
        #expect(await store.resident == nil)
        #expect(await store.residency == .nonResident(.ledgerRefusal))

        ledger.configure(budget: .bytes(row.budget), physicalMemoryBytes: 8192)
        let refusals = ledger.refusalCount
        try await store.deleteAll()
        #expect((await store.resident != nil) == row.resident)
        #expect(await store.residency == row.residency)
        if row.resident { #expect(ledger.refusalCount == refusals) }
        await storage.close()
    }

    @Test func storeRelease() async throws {
        let storage = try await memoryStorage()
        let ledger = ResidentMemoryLedger(budget: .bytes(4096), physicalMemoryBytes: 8192)
        var store: InvertedIndexStore? = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        try await store?.index(itemID: "a", tokens: ["red"])
        _ = try await store?.topK(queryTerms: ["red"], k: 10)
        #expect(ledger.reservedBytes == 236)
        store = nil
        #expect(ledger.reservedBytes == 0)
        await storage.close()
    }

    @Test func refusalAndRecovery() async throws {
        let storage = try await memoryStorage()
        let ledger = ResidentMemoryLedger(budget: .bytes(0), physicalMemoryBytes: 8192)
        let ample = ResidentMemoryLedger(budget: .bytes(4096), physicalMemoryBytes: 8192)
        let store = InvertedIndexStore(storage: storage, residentMemoryLedger: ledger)
        let resident = InvertedIndexStore(storage: storage, residentMemoryLedger: ample)
        try await store.index(itemID: "a", tokens: ["red", "blue"])
        try await store.index(itemID: "b", tokens: ["blue"])
        try await store.index(itemID: "c", tokens: ["green"])
        let expected = try await resident.topK(queryTerms: ["red", "blue"], k: 10)
        #expect(try await store.topK(queryTerms: ["red", "blue"], k: 10) == expected)
        #expect(await store.resident == nil)
        #expect(ledger.refusalCount == 1)
        #expect(await store.residency == .nonResident(.ledgerRefusal))
        #expect(try await store.topK(queryTerms: ["red", "blue"], k: 10) == expected)
        #expect(ledger.refusalCount == 2)
        #expect(await store.counts == KeywordCorpusCounts(documents: 3, totalLength: 4, postings: 4, distinctTerms: 3))
        try await store.index(itemID: "a", tokens: ["green", "green"])
        try await store.remove(itemID: "b")
        try await store.index(itemID: "d", tokens: ["blue", "gold"])
        await store.beginWrites()
        let changes = try await storage.transaction(isolation: .serializable) { txn in
            let first = try await store.index(itemID: "d", tokens: ["green"], into: txn.rowStore)
            let second = try await store.index(itemID: "d", tokens: ["red", "blue"], into: txn.rowStore)
            return [first, second]
        }
        await store.commitWrites(changes)
        #expect(await store.counts == KeywordCorpusCounts(documents: 3, totalLength: 5, postings: 4, distinctTerms: 3))
        let terms = try await storage.rowStore.query(table: "iix_termfreqs", where: nil)
        let lengths = try await storage.rowStore.query(table: "iix_doclens", where: nil)
        #expect(terms.count == 4)
        #expect(Set(terms.compactMap { row -> String? in
            if case let .text(term)? = row["term"] { return term }
            return nil
        }) == ["green", "red", "blue"])
        #expect(lengths.count == 3)
        #expect(lengths.compactMap { row -> Int64? in
            if case let .int(length)? = row["length"] { return length }
            return nil
        }.sorted() == [1, 2, 2])
        ledger.configure(budget: .bytes(4096), physicalMemoryBytes: 8192)
        #expect(try await store.topK(queryTerms: ["green"], k: 10).map(\.itemID) == ["a", "c"])
        #expect(await store.residency == .resident)
        #expect(await store.resident != nil)
        #expect(ledger.reservedBytes == 720)
        #expect(ledger.refusalCount == 2)
        ledger.configure(budget: .bytes(0), physicalMemoryBytes: 8192)
        #expect(try await store.topK(queryTerms: ["green"], k: 10).map(\.itemID) == ["a", "c"])
        #expect(ledger.refusalCount == 2)
        #expect(ledger.reservedBytes == 720)
        #expect(await store.residency == .resident)
        await storage.close()
    }
}
