// ProviderVocabStorageTests: whole blob persist tests. The suite and its traits are declared in ProviderVocabStorageTests.swift.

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
    /// The non-decomposing branch of `persistCounts` writes the caller's blob verbatim
    /// into `corpus_provider_counts`, clears the target model's v4 payloads and their
    /// dictionary claims, and makes no query, write, delete or count against
    /// `corpus_provider_vocab`. Another model's v4 payloads, including a term they share
    /// with the target model, are left as they were.
    ///
    /// Setup and verification are as in the decomposing test. The rolled-back phase runs
    /// first and must leave the stale target payloads in place.
    ///
    /// Cross-port vector: `wholeBlobFixture` (eight binary bytes followed by ASCII), with
    /// the same anchors as the decomposing test: documentCount 3, vocabSize 7,
    /// updatedAt 1_750_000_000 (`now`).
    @Test("whole-blob persist stores the blob byte-for-byte, clears the target model's v4 payloads, never touches corpus_provider_vocab")
    func wholeBlobPersistNeverTouchesVocab() async throws {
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
        let staleTarget: [(term: String, vector: Data)] = [
            (term: "stale-term", vector: vector(seed: 6)),
            (term: "shared-term", vector: vector(seed: 7))
        ]
        try await store.replaceTermPayloads(
            modelID: modelID, terms: staleTarget, into: storage.rowStore)
        let otherModelID = "lsa-v1"
        let otherModel: [(term: String, vector: Data)] = [
            (term: "shared-term", vector: vector(seed: 8)),
            (term: "lsa-only", vector: vector(seed: 9))
        ]
        try await store.replaceTermPayloads(
            modelID: otherModelID, terms: otherModel, into: storage.rowStore)

        // Non-decomposing: one fixed, nonempty whole blob.
        let wholeBlob = Self.wholeBlobFixture
        let provider = WholeBlobCountsProvider(blob: wholeBlob)
        #expect(provider.decomposeCounts() == nil,
                "fixture: this provider must not decompose, or this test does not reach the whole-blob branch")
        #expect(!wholeBlob.isEmpty, "fixture: the whole blob must be nonempty")

        // Rolled back: the stale target payloads, the other model's payloads, the legacy
        // counts row and the legacy anchors must all read back unchanged.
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
        let targetAfterRollback = try await store.loadTermPayloads(modelID: modelID)
        #expect(termMap(targetAfterRollback) == termMap(staleTarget),
                "a rolled-back persist must leave the target model's stale v4 payloads in place")
        let otherAfterRollback = try await store.loadTermPayloads(modelID: otherModelID)
        #expect(termMap(otherAfterRollback) == termMap(otherModel),
                "a rolled-back persist must leave another model's v4 payloads in place")
        let rollbackVocab = await vocabAccesses(in: rollbackLog)
        #expect(rollbackVocab.isEmpty,
                "whole-blob branch, rolled-back phase: corpus_provider_vocab must not be accessed; observed \(rollbackVocab)")

        // Committed: the blob lands byte-for-byte, the target payloads go, the other model's
        // payloads stay, and the fixed anchors are stored.
        let commitLog = TableAccessLog()
        try await persist(
            into: storage, store: store, provider: provider,
            documentCount: 3, vocabSize: 7, updatedAt: now,
            commit: true, recordedIn: commitLog)

        let committed = try await store.load(modelID: modelID, modelVersion: modelVersion)
        #expect(committed?.counts == wholeBlob,
                "the counts column must hold the caller's whole blob byte-for-byte")
        #expect(committed?.documentCount == 3 && committed?.vocabSize == 7,
                "the persisted anchors must be the ones passed in")
        #expect(committed?.updatedAt == now,
                "updated_at must be the caller's instant")
        let targetPayloads = try await store.loadTermPayloads(modelID: modelID)
        #expect(targetPayloads.isEmpty,
                "the target model's stale v4 payloads must be cleared by a whole-blob persist")
        let otherPayloads = try await store.loadTermPayloads(modelID: otherModelID)
        #expect(termMap(otherPayloads) == termMap(otherModel),
                "another model's v4 payloads must survive a whole-blob persist for a different model")
        let vocabAfterCommit = try await store.loadVocab(modelID: modelID, modelVersion: modelVersion)
        #expect(termMap(vocabAfterCommit) == ["legacy-term": legacyTerm.vector],
                "the v3 term row must be untouched by persist")
        let commitVocab = await vocabAccesses(in: commitLog)
        #expect(commitVocab.isEmpty,
                "whole-blob branch, committed phase: corpus_provider_vocab must not be accessed; observed \(commitVocab)")
        let commitCalls = await commitLog.calls
        #expect(commitCalls.contains(RowStoreCall(operation: .upsert, table: "corpus_provider_counts")),
                "the persist must write through the caller-supplied transaction row store")
        await storage.close()
    }
}
