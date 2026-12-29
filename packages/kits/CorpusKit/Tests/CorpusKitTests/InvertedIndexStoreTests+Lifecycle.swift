// InvertedIndexStoreTests: lifecycle tests. The suite and its traits are declared in InvertedIndexStoreTests.swift.
// Past 150 lines: the store's lifecycle (index, remove, deleteAll, reopen, re-index), six argument tables over IndexStoreBackend.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitInMemory
@testable import CorpusKit
import CorpusKitProviders
import CorpusKitTestSupport

extension InvertedIndexStoreTests {
    @Test("Index then top-k returns correct results", arguments: IndexStoreBackend.allCases)
    func indexAndTopK(_ backend: IndexStoreBackend) async throws {
        let (storage, store) = try await makeStore(backend)
        defer { Task { await storage.close() } }

        let tok = DeterministicTokenizer()
        try await store.index(
            itemID: "item-1",
            tokens: tok.keywordTokens("cat cat dog")
        )
        try await store.index(
            itemID: "item-2",
            tokens: tok.keywordTokens("cat bird")
        )
        try await store.index(
            itemID: "item-3",
            tokens: tok.keywordTokens("dog dog dog bird")
        )

        let hits = try await store.topK(
            queryTerms: tok.keywordTokens("cat dog"),
            k: 2
        )
        #expect(hits.count == 2)
        // item-1 has both cat and dog → should rank first
        #expect(hits[0].itemID == "item-1",
                "item-1 (cat+dog) must rank first, got \(hits[0].itemID)")
        // Scores must be positive
        #expect(hits[0].impact > 0)
    }

    @Test("Remove drops document from query results", arguments: IndexStoreBackend.allCases)
    func removeDropsDocument(_ backend: IndexStoreBackend) async throws {
        let (storage, store) = try await makeStore(backend)
        defer { Task { await storage.close() } }

        let tok = DeterministicTokenizer()
        try await store.index(
            itemID: "ephemeral-doc",
            tokens: tok.keywordTokens("ephemeral content keyword")
        )
        #expect(try await store.documentCount() == 1)

        var hits = try await store.topK(queryTerms: tok.keywordTokens("ephemeral"), k: 5)
        #expect(!hits.isEmpty, "should find ephemeral doc before removal")

        try await store.remove(itemID: "ephemeral-doc")
        #expect(try await store.documentCount() == 0)

        hits = try await store.topK(queryTerms: tok.keywordTokens("ephemeral"), k: 5)
        #expect(hits.isEmpty, "should not find removed doc")
    }

    @Test("Remove deletes exactly the item's rows in one transaction of its own",
          arguments: IndexStoreBackend.allCases)
    func removeDeletesInOneTransaction(_ backend: IndexStoreBackend) async throws {
        let (storage, store, counter) = try await makeCountedStoreWithTwoDocs(backend)
        defer { Task { await storage.close() } }
        let directBefore = counter.directDeletes
        let transactionsBefore = counter.iixDeleteTransactions

        try await store.remove(itemID: "doc-1")

        #expect(counter.directDeletes - directBefore == 0,
                "remove must not delete iix_ rows as autocommits on the storage's row store")
        #expect(counter.iixDeleteTransactions - transactionsBefore == 1,
                "remove must delete both tables' rows in one transaction")
        #expect(try await termFreqRows(storage) == [
            TermFreqRow("beta", "doc-2", 1), TermFreqRow("gamma", "doc-2", 1)
        ])
        #expect(try await docLenRows(storage) == [DocLenRow("doc-2", 2)])
        #expect(try await store.topK(queryTerms: ["alpha"], k: 10).isEmpty)
        #expect(try await store.topK(queryTerms: ["gamma"], k: 10).map(\.itemID) == ["doc-2"])
    }

    @Test("deleteAll deletes every row in one transaction of its own",
          arguments: IndexStoreBackend.allCases)
    func deleteAllDeletesInOneTransaction(_ backend: IndexStoreBackend) async throws {
        let (storage, store, counter) = try await makeCountedStoreWithTwoDocs(backend)
        defer { Task { await storage.close() } }
        let directBefore = counter.directDeletes
        let transactionsBefore = counter.iixDeleteTransactions

        try await store.deleteAll()

        #expect(counter.directDeletes - directBefore == 0,
                "deleteAll must not delete iix_ rows as autocommits on the storage's row store")
        #expect(counter.iixDeleteTransactions - transactionsBefore == 1,
                "deleteAll must delete both tables' rows in one transaction")
        #expect(try await termFreqRows(storage).isEmpty)
        #expect(try await docLenRows(storage).isEmpty)
        #expect(try await store.documentCount() == 0)
        #expect(try await store.topK(queryTerms: ["gamma"], k: 10).isEmpty)
    }

    @Test("Store survives close and reopen with state intact", arguments: IndexStoreBackend.allCases)
    func closeAndReopenRetainsState(_ backend: IndexStoreBackend) async throws {
        let storage = try await makeStorage(backend)

        let tok = DeterministicTokenizer()

        do {
            let store = try await InvertedIndexStore.openForStorage(storage: storage)
            try await store.open()
            try await store.index(
                itemID: "persistent-1",
                tokens: tok.keywordTokens("persistent data storage")
            )
            try await store.index(
                itemID: "persistent-2",
                tokens: tok.keywordTokens("data analysis machine")
            )
        }

        let store2 = try await InvertedIndexStore.openForStorage(storage: storage)
        try await store2.open()

        let count = try await store2.documentCount()
        #expect(count == 2, "State must persist across InvertedIndexStore reopen, got \(count)")

        let hits = try await store2.topK(queryTerms: tok.keywordTokens("data"), k: 5)
        #expect(!hits.isEmpty, "Persisted index must answer queries after reopen")

        await storage.close()
    }

    @Test("Re-indexing an item replaces its term frequencies", arguments: IndexStoreBackend.allCases)
    func reIndexReplaces(_ backend: IndexStoreBackend) async throws {
        let (storage, store) = try await makeStore(backend)
        defer { Task { await storage.close() } }

        let tok = DeterministicTokenizer()

        try await store.index(
            itemID: "mutable-item",
            tokens: tok.keywordTokens("original content")
        )
        var hits = try await store.topK(queryTerms: tok.keywordTokens("original"), k: 5)
        #expect(!hits.isEmpty, "original content must be findable")

        // Re-index with completely different content.
        try await store.index(
            itemID: "mutable-item",
            tokens: tok.keywordTokens("completely different text")
        )
        hits = try await store.topK(queryTerms: tok.keywordTokens("original"), k: 5)
        #expect(hits.isEmpty, "after re-index, original term must not be findable")

        hits = try await store.topK(queryTerms: tok.keywordTokens("different"), k: 5)
        #expect(!hits.isEmpty, "after re-index, new term must be findable")
        #expect(try await store.documentCount() == 1,
                "doc count must stay 1 after re-index, not double-count")
    }
}
