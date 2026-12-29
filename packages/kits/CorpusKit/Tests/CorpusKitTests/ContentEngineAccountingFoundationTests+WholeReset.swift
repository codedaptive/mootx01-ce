import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension ContentEngineAccountingFoundationTests {
    @Test(arguments: [2, 3])
    func wholeResetPreV4StoreCases(version: Int) async throws {
        let schema = CorpusProviderCountsStore.schemaDeclaration
        // The first two tables form v2; the third adds vocabulary in v3.
        let storage = try await Self.migratedStorage(SchemaDeclaration(
            kitID: schema.kitID, version: version, tables: Array(schema.tables.prefix(version))))
        let counts = CorpusProviderCountsStore(storage: storage)
        try await counts.upsert(PersistedCounts(modelID: "m", modelVersion: "1", counts: Data([1]),
            documentCount: 1, vocabSize: 1, updatedAt: Self.fixedNow))
        if version == 3 {
            try await counts.replaceVocab(modelID: "m", modelVersion: "1", terms: [("a", Data([1]))],
                                          into: storage.rowStore)
        }
        try await counts.deleteAll()
        #expect(try await storage.rowStore.count(table: "corpus_provider_counts", where: nil) == 0)
        if version == 3 {
            #expect(try await storage.rowStore.count(table: "corpus_provider_vocab", where: nil) == 0)
        }
        #expect(try await storage.tableExists("corpus_provider_term_dictionary") == false)
        #expect(try await storage.tableExists("corpus_provider_term_payload") == false)
    }

    @Test func counts_reset_deletes_in_contract_order_through_the_caller_transaction() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        try await seedCounts(storage, counts)
        storage.events.clear()
        try await storage.transaction(isolation: .serializable) { txn in
            try await counts.deleteAll(into: txn.rowStore, presentTables: Set(Self.countsTables))
        }
        #expect(storage.events.all.first == "transaction")
        let deletes = storage.events.all.filter { $0.hasPrefix("delete ") }
        #expect(deletes == [
            "delete corpus_provider_count_references",
            "delete corpus_provider_counts",
            "delete corpus_provider_vocab",
            "delete corpus_provider_term_dictionary",
            "delete corpus_provider_term_payload",
        ])
    }

    @Test func public_counts_delete_all_keeps_the_order_and_opens_no_transaction() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        try await seedCounts(storage, counts)
        storage.events.clear()
        try await counts.deleteAll()
        let deletes = storage.events.all.filter { $0.hasPrefix("delete ") }
        #expect(deletes == [
            "delete corpus_provider_count_references",
            "delete corpus_provider_counts",
            "delete corpus_provider_vocab",
            "delete corpus_provider_term_dictionary",
            "delete corpus_provider_term_payload",
        ])
        #expect(!storage.events.all.contains("transaction"))
    }

    /// An injected delete failure at each boundary rolls back every earlier delete of the reset.
    @Test(arguments: countsTables)
    func counts_reset_rolls_back_every_earlier_delete_when_one_delete_fails(failingTable: String) async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let trained = try await seedCounts(storage, counts)
        let before = try await countsState(storage, counts, modelID: trained.modelID, modelVersion: trained.modelVersion)
        storage.failDeleteTable = failingTable

        await expectInjectedDelete(failingTable) {
            try await storage.transaction(isolation: .serializable) { txn in
                try await counts.deleteAll(into: txn.rowStore, presentTables: Set(Self.countsTables))
            }
        }
        storage.failDeleteTable = nil

        let after = try await countsState(storage, counts, modelID: trained.modelID, modelVersion: trained.modelVersion)
        #expect(after == before)
    }

    @Test func counts_reset_inside_the_block_uses_only_the_block_handle() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let trained = try await seedCounts(storage, counts)
        storage.outerHandleRefuses = true
        try await storage.transaction(isolation: .serializable) { txn in
            try await counts.deleteAll(into: txn.rowStore, presentTables: Set(Self.countsTables))
        }
        storage.outerHandleRefuses = false
        let after = try await countsState(storage, counts, modelID: trained.modelID, modelVersion: trained.modelVersion)
        let remainingRows = after.rowsByTable.values.filter { $0 != 0 }
        #expect(remainingRows.isEmpty)
        #expect(after.counts == nil)
    }

    @Test func basis_reset_rolls_back_when_its_delete_fails() async throws {
        let storage = try await Self.migratedStorage(BasisStore.schemaDeclaration)
        let basis = BasisStore(storage: storage)
        let payload = Data([1, 2, 3])
        try await basis.upsert(PersistedBasis(
            modelID: "m", modelVersion: "1", basis: payload, trainedAt: Self.fixedNow, trainedChunkCount: 1))
        storage.failDeleteTable = "corpus_provider_basis"

        await expectInjectedDelete("corpus_provider_basis") {
            try await storage.transaction(isolation: .serializable) { txn in
                try await basis.deleteAll(into: txn.rowStore)
            }
        }
        storage.failDeleteTable = nil

        let loaded = try await basis.load(modelID: "m", modelVersion: "1")
        #expect(loaded?.basis == payload)
    }

    /// Basis reset first, then counts reset, in one caller transaction. The counts
    /// delete fails, so the basis delete is rolled back too.
    @Test func composed_basis_then_counts_reset_rolls_back_both_when_a_counts_delete_fails() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration, BasisStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let basis = BasisStore(storage: storage)
        let trained = try await seedCounts(storage, counts)
        try await basis.upsert(PersistedBasis(
            modelID: trained.modelID, modelVersion: trained.modelVersion, basis: trained.serializeBasis(),
            trainedAt: Self.fixedNow, trainedChunkCount: 3))
        let before = try await countsState(storage, counts, modelID: trained.modelID, modelVersion: trained.modelVersion)
        storage.failDeleteTable = "corpus_provider_term_dictionary"

        await expectInjectedDelete("corpus_provider_term_dictionary") {
            try await storage.transaction(isolation: .serializable) { txn in
                try await basis.deleteAll(into: txn.rowStore)
                try await counts.deleteAll(into: txn.rowStore, presentTables: Set(Self.countsTables))
            }
        }
        storage.failDeleteTable = nil

        let after = try await countsState(storage, counts, modelID: trained.modelID, modelVersion: trained.modelVersion)
        let basisAfter = try await basis.load(modelID: trained.modelID, modelVersion: trained.modelVersion)
        #expect(after == before)
        #expect(basisAfter != nil)
    }
}
