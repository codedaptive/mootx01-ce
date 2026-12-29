import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import CorpusKit
import CorpusKitTestSupport

@Suite("InvertedIndexStore — persistence round-trip on inMemory", .serialized, .scratchDirectory)
struct InvertedIndexStoreTests: IndexStoreRows {
    @Test("Indexing writes exactly one row per distinct term and one length row per item")
    func indexWritesExactRows() async throws {
        let (storage, store) = try await makeStore(.inMemory)
        defer { Task { await storage.close() } }

        try await store.index(itemID: "doc-1", tokens: Self.doc1V1)
        try await store.index(itemID: "doc-2", tokens: Self.doc2)

        #expect(try await termFreqRows(storage) == Self.firstIndexTermFreqs)
        #expect(try await docLenRows(storage) == Self.firstIndexDocLens)
    }

    @Test("Re-indexing an item replaces exactly its rows and leaves the others")
    func reIndexReplacesExactRows() async throws {
        let (storage, store) = try await makeStore(.inMemory)
        defer { Task { await storage.close() } }

        try await store.index(itemID: "doc-1", tokens: Self.doc1V1)
        try await store.index(itemID: "doc-2", tokens: Self.doc2)
        #expect(Set(try await store.topK(queryTerms: ["gamma"], k: 10).map(\.itemID)) == ["doc-1", "doc-2"])

        try await store.index(itemID: "doc-1", tokens: Self.doc1V2)

        #expect(try await termFreqRows(storage) == Self.reIndexTermFreqs)
        #expect(try await docLenRows(storage) == Self.reIndexDocLens)
        #expect(try await store.topK(queryTerms: ["gamma"], k: 10).map(\.itemID) == ["doc-2"])
        #expect(try await store.documentCount() == 2)
    }

    @Test("Re-indexing an item with no tokens leaves it no rows")
    func reIndexWithNoTokensClearsItem() async throws {
        let (storage, store) = try await makeStore(.inMemory)
        defer { Task { await storage.close() } }

        try await store.index(itemID: "doc-1", tokens: Self.doc1V1)
        try await store.index(itemID: "doc-2", tokens: Self.doc2)
        try await store.index(itemID: "doc-1", tokens: [])

        #expect(try await termFreqRows(storage) == [
            TermFreqRow("beta", "doc-2", 1), TermFreqRow("gamma", "doc-2", 1)
        ])
        #expect(try await docLenRows(storage) == [DocLenRow("doc-2", 2)])
        #expect(try await store.topK(queryTerms: ["alpha"], k: 10).isEmpty)
    }

    @Test("Indexing one item twice in one transaction leaves the second version's rows")
    func sameItemTwiceInOneTransaction() async throws {
        let (storage, store) = try await makeStore(.inMemory)
        defer { Task { await storage.close() } }

        try await store.index(itemID: "doc-2", tokens: Self.doc2)
        let doc1V1 = Self.doc1V1, doc1V2 = Self.doc1V2
        #expect(try await store.topK(queryTerms: ["gamma"], k: 10).map(\.itemID) == ["doc-2"])
        await store.beginWrites()
        do {
            let changes = try await storage.transaction(isolation: .serializable) { txn in
                let first = try await store.index(itemID: "doc-1", tokens: doc1V1, into: txn.rowStore)
                let second = try await store.index(itemID: "doc-1", tokens: doc1V2, into: txn.rowStore)
                return [first, second]
            }
            await store.commitWrites(changes)
        } catch {
            await store.abandonWrites()
            throw error
        }
        #expect(await store.resident?.overlayDocumentCount == 1)
        #expect(await store.resident?.totalLength == 7)

        #expect(try await termFreqRows(storage) == Self.reIndexTermFreqs)
        #expect(try await docLenRows(storage) == Self.reIndexDocLens)
        #expect(try await store.topK(queryTerms: ["gamma"], k: 10).map(\.itemID) == ["doc-2"])
    }

    @Test("an index built during a rolled-back transaction is not served afterwards")
    func rolledBackIndexIsNotServed() async throws {
        let (storage, store) = try await makeStore(.inMemory)
        defer { Task { await storage.close() } }
        try await store.index(itemID: "kept", tokens: ["stable", "words"])
        await store.beginWrites()
        do {
            try await storage.transaction(isolation: .serializable) { txn -> Void in
                _ = try await store.index(itemID: "phantom-doc", tokens: ["phantom", "words"], into: txn.rowStore)
                #expect(try await store.topK(queryTerms: ["phantom"], k: 5).count == 1)
                throw IndexRollback()
            }
            Issue.record("the transaction must roll back")
        } catch {
            await store.abandonWrites()
            guard error is IndexRollback else { throw error }
        }
        #expect(await store.openWrites == 0)
        #expect(try await store.topK(queryTerms: ["phantom"], k: 5).isEmpty)
        #expect(try await store.topK(queryTerms: ["stable"], k: 5).count == 1)
    }
}
