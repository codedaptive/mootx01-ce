// ProviderVocabStorageTests: decomposing persist tests. The suite and its traits are declared in ProviderVocabStorageTests.swift.

import Testing
import Foundation
import CorpusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SynapseKit
import CorpusKitTestSupport
import CorpusKitProviders

extension ProviderVocabStorageTests {
    // MARK: - Persist path and the v3 vocabulary table
    /// The decomposing branch of `persistCounts` writes the current layout only: the
    /// header into `corpus_provider_counts`, and the v4 term dictionary and payload
    /// pair. It makes no query, write, delete or count against `corpus_provider_vocab`.
    ///
    /// Setup reproduces a fielded estate: the v2 counts row, a v3 term row, and a stale
    /// v4 payload for this model. Setup and verification use the store's own row store,
    /// so the recorder sees only the persist call. The persist runs through a
    /// caller-supplied transaction twice, first rolled back and then committed, so the
    /// transaction's rollback and commit behaviour is checked as well.
    ///
    /// Cross-port vector: RandomIndexing trained on `decompositionCorpus`, which yields
    /// the term set `decompositionTerms` and a header that opens with the "RICT" magic.
    /// Anchors: documentCount 3, vocabSize 7, updatedAt 1_750_000_000 (`now`).
    @Test("decomposing persist writes the header and v4 pair, never touches corpus_provider_vocab")
    func decomposingPersistNeverTouchesVocab() async throws {
        let storage = try scratch()
        try await storage.migrate(to: legacySchemaV2)
        let legacyStore = CorpusProviderCountsStore(storage: storage)
        let legacyBlob = Data("legacy-serialized-counts".utf8)
        try await legacyStore.upsert(PersistedCounts(
            modelID: modelID, modelVersion: modelVersion,
            counts: legacyBlob, documentCount: 7, vocabSize: 3, updatedAt: now))
        try await migrateSchema(of: storage, to: CorpusProviderCountsStore.schemaDeclaration, admission: mintSchemaUpgradeAdmission())
        let store = CorpusProviderCountsStore(storage: storage)

        // Setup, through the store's own row store (not recorded).
        let legacyTerm = (term: "legacy-term", vector: vector(seed: 5))
        try await store.replaceVocab(
            modelID: modelID, modelVersion: modelVersion,
            terms: [legacyTerm], into: storage.rowStore)
        try await store.replaceTermPayloads(
            modelID: modelID,
            terms: [(term: "stale-term", vector: vector(seed: 6))],
            into: storage.rowStore)

        let provider = RandomIndexingProvider(modelID: modelID, modelVersion: modelVersion)
        provider.trainOnCorpus(texts: Self.decompositionCorpus)
        let decomposed = try #require(
            provider.decomposeCounts(),
            "RandomIndexing must decompose, or this test does not reach the decomposing branch")
        #expect(Set(decomposed.terms.map(\.term)) == Self.decompositionTerms,
                "fixture: the three-text corpus must yield the canonical token set")
        #expect(decomposed.header.prefix(4) == Data("RICT".utf8),
                "fixture: the header must carry the RandomIndexing counts magic")

        // Rolled back: the transaction discards the header, the payloads and the anchors,
        // so the legacy state must read back exactly as it was set up.
        let rollbackLog = TableAccessLog()
        try await persist(
            into: storage, store: store, provider: provider,
            documentCount: 99, vocabSize: 123,
            updatedAt: Date(timeIntervalSince1970: 1_750_000_060),
            commit: false, recordedIn: rollbackLog)

        let afterRollback = try await store.load(modelID: modelID, modelVersion: modelVersion)
        #expect(afterRollback?.counts == legacyBlob,
                "a rolled-back persist must leave the legacy counts blob in place")
        #expect(afterRollback?.documentCount == 7 && afterRollback?.vocabSize == 3,
                "a rolled-back persist must leave the legacy anchors in place")
        #expect(afterRollback?.updatedAt == now,
                "a rolled-back persist must leave the legacy updated_at in place")
        let payloadsAfterRollback = try await store.loadTermPayloads(modelID: modelID)
        #expect(termMap(payloadsAfterRollback) == ["stale-term": vector(seed: 6)],
                "a rolled-back persist must leave the stale v4 payload in place")
        let rollbackVocab = await vocabAccesses(in: rollbackLog)
        #expect(rollbackVocab.isEmpty,
                "decomposing branch, rolled-back phase: corpus_provider_vocab must not be accessed; observed \(rollbackVocab)")

        // Committed: the current header, the v4 pair and the fixed anchors must all land.
        let commitLog = TableAccessLog()
        try await persist(
            into: storage, store: store, provider: provider,
            documentCount: 3, vocabSize: 7, updatedAt: now,
            commit: true, recordedIn: commitLog)

        let committed = try await store.load(modelID: modelID, modelVersion: modelVersion)
        #expect(committed?.counts == decomposed.header,
                "the counts column must hold the current header")
        #expect(committed?.documentCount == 3 && committed?.vocabSize == 7,
                "the persisted anchors must be the ones passed in")
        #expect(committed?.updatedAt == now,
                "updated_at must be the caller's instant")
        let payloads = try await store.loadTermPayloads(modelID: modelID)
        #expect(payloads.count == decomposed.terms.count
                && termMap(payloads) == termMap(decomposed.terms),
                "the v4 pair must hold exactly the decomposed terms, and the stale payload must be gone")
        let vocabAfterCommit = try await store.loadVocab(modelID: modelID, modelVersion: modelVersion)
        #expect(termMap(vocabAfterCommit) == ["legacy-term": legacyTerm.vector],
                "the v3 term row must be untouched by persist")
        let commitVocab = await vocabAccesses(in: commitLog)
        #expect(commitVocab.isEmpty,
                "decomposing branch, committed phase: corpus_provider_vocab must not be accessed; observed \(commitVocab)")
        let commitCalls = await commitLog.calls
        #expect(commitCalls.contains(RowStoreCall(operation: .upsert, table: "corpus_provider_counts")),
                "the persist must write through the caller-supplied transaction row store")
        await storage.close()
    }
}
