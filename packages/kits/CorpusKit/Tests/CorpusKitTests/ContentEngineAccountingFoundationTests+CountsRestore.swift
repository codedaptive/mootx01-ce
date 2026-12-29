// Past 150 lines: the counts restore seam with real providers in the caller transaction (v4, v3 and legacy rows, the miss cases, the invalidation-sentinel flushes, the public paths); eleven tests of one seam.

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
    // MARK: Counts and basis seams: real providers, caller transaction

    /// The restore reads the v4 term rows, the header and the dictionary through the
    /// caller's handle. The outer handle refuses every operation.
    @Test func counts_restore_reads_uncommitted_v4_rows_from_the_caller_transaction() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let trained = trainedRandomIndexing()
        storage.outerHandleRefuses = true

        let restored: Data? = try await storage.transaction(isolation: .serializable) { txn in
            try await counts.persistCounts(
                provider: trained, modelID: trained.modelID, modelVersion: trained.modelVersion,
                documentCount: 3, vocabSize: trained.countsVocabularySize, updatedAt: Self.fixedNow,
                into: txn.rowStore)
            let fresh = RandomIndexingProvider()
            let found = try await counts.restoreCounts(
                into: fresh, modelID: trained.modelID, modelVersion: trained.modelVersion, from: txn.rowStore)
            return found ? fresh.serializeCounts() : nil
        }
        #expect(restored == trained.serializeCounts())
    }

    @Test func counts_restore_reads_uncommitted_v3_vocabulary_when_v4_is_absent() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let trained = trainedRandomIndexing()
        let decomposed = try #require(trained.decomposeCounts())
        let header = decomposed.header
        let terms = decomposed.terms
        storage.outerHandleRefuses = true

        let restored: Data? = try await storage.transaction(isolation: .serializable) { txn in
            try await counts.upsert(PersistedCounts(
                modelID: trained.modelID, modelVersion: trained.modelVersion, counts: header,
                documentCount: 3, vocabSize: terms.count, updatedAt: Self.fixedNow), into: txn.rowStore)
            try await counts.replaceVocab(
                modelID: trained.modelID, modelVersion: trained.modelVersion, terms: terms, into: txn.rowStore)
            let fresh = RandomIndexingProvider()
            let found = try await counts.restoreCounts(
                into: fresh, modelID: trained.modelID, modelVersion: trained.modelVersion, from: txn.rowStore)
            return found ? fresh.serializeCounts() : nil
        }
        #expect(restored == trained.serializeCounts())
    }

    @Test func counts_restore_reads_an_uncommitted_legacy_blob_when_no_term_rows_exist() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let trained = trainedRandomIndexing()
        storage.outerHandleRefuses = true

        let restored: Data? = try await storage.transaction(isolation: .serializable) { txn in
            try await counts.upsert(PersistedCounts(
                modelID: trained.modelID, modelVersion: trained.modelVersion, counts: trained.serializeCounts(),
                documentCount: 3, vocabSize: trained.countsVocabularySize, updatedAt: Self.fixedNow), into: txn.rowStore)
            let fresh = RandomIndexingProvider()
            let found = try await counts.restoreCounts(
                into: fresh, modelID: trained.modelID, modelVersion: trained.modelVersion, from: txn.rowStore)
            return found ? fresh.serializeCounts() : nil
        }
        #expect(restored == trained.serializeCounts())
    }

    @Test func counts_restore_miss_reports_false_for_an_absent_row_in_the_caller_transaction() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let probe = RandomIndexingProvider()
        storage.outerHandleRefuses = true

        let outcome: (found: Bool, missing: Bool) = try await storage.transaction(isolation: .serializable) { txn in
            let found = try await counts.restoreCounts(
                into: RandomIndexingProvider(), modelID: probe.modelID, modelVersion: probe.modelVersion,
                from: txn.rowStore)
            let missing = try await counts.restoreMisses(
                modelID: probe.modelID, modelVersion: probe.modelVersion,
                currentFrame: probe.serializeCounts(), from: txn.rowStore)
            return (found, missing)
        }
        #expect(outcome.found == false)
        #expect(outcome.missing == true)
    }

    @Test func counts_restore_miss_reports_false_for_the_invalidation_sentinel_and_keeps_the_row() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let probe = RandomIndexingProvider()
        storage.outerHandleRefuses = true

        let outcome: (found: Bool, missing: Bool, stillSentinel: Bool) = try await storage.transaction(isolation: .serializable) { txn in
            try await counts.upsert(PersistedCounts(
                modelID: probe.modelID, modelVersion: probe.modelVersion,
                counts: CorpusProviderCountsStore.invalidatedCountsSentinel,
                documentCount: 1, vocabSize: 1, updatedAt: Self.fixedNow), into: txn.rowStore)
            let found = try await counts.restoreCounts(
                into: RandomIndexingProvider(), modelID: probe.modelID, modelVersion: probe.modelVersion,
                from: txn.rowStore)
            let missing = try await counts.restoreMisses(
                modelID: probe.modelID, modelVersion: probe.modelVersion,
                currentFrame: probe.serializeCounts(), from: txn.rowStore)
            let stored = try await counts.load(modelID: probe.modelID, modelVersion: probe.modelVersion, from: txn.rowStore)
            return (found, missing, stored?.counts == CorpusProviderCountsStore.invalidatedCountsSentinel)
        }
        #expect(outcome.found == false)
        #expect(outcome.missing == true)
        #expect(outcome.stillSentinel == true)
    }

    /// A counts blob with the same magic and another format version is a miss.
    @Test func counts_restore_miss_reports_false_for_a_stale_frame_version() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let trained = trainedRandomIndexing()
        var stale = [UInt8](trained.serializeCounts())
        stale[4] = stale[4] &+ 1
        storage.outerHandleRefuses = true
        let staleFrame = Data(stale)

        let outcome: (found: Bool, missing: Bool) = try await storage.transaction(isolation: .serializable) { txn in
            try await counts.upsert(PersistedCounts(
                modelID: trained.modelID, modelVersion: trained.modelVersion, counts: staleFrame,
                documentCount: 3, vocabSize: 1, updatedAt: Self.fixedNow), into: txn.rowStore)
            let found = try await counts.restoreCounts(
                into: RandomIndexingProvider(), modelID: trained.modelID, modelVersion: trained.modelVersion,
                from: txn.rowStore)
            let missing = try await counts.restoreMisses(
                modelID: trained.modelID, modelVersion: trained.modelVersion,
                currentFrame: trained.serializeCounts(), from: txn.rowStore)
            return (found, missing)
        }
        #expect(outcome.found == false)
        #expect(outcome.missing == true)
    }

    @Test func counts_restore_throws_decoding_failure_for_a_nonempty_corrupt_blob() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let probe = RandomIndexingProvider()
        try await counts.upsert(PersistedCounts(
            modelID: probe.modelID, modelVersion: probe.modelVersion, counts: Data("garbage bytes".utf8),
            documentCount: 1, vocabSize: 1, updatedAt: Self.fixedNow))
        await expectDecodingFailure {
            try await counts.restoreCounts(
                into: RandomIndexingProvider(), modelID: probe.modelID, modelVersion: probe.modelVersion,
                from: storage.rowStore)
        }
    }

    @Test func flush_without_clear_keeps_a_stored_invalidation_sentinel() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let trained = trainedRandomIndexing()
        try await counts.upsert(PersistedCounts(
            modelID: trained.modelID, modelVersion: trained.modelVersion,
            counts: CorpusProviderCountsStore.invalidatedCountsSentinel,
            documentCount: 1, vocabSize: 1, updatedAt: Self.fixedNow))
        try await counts.persistCounts(
            provider: trained, modelID: trained.modelID, modelVersion: trained.modelVersion,
            documentCount: 3, vocabSize: trained.countsVocabularySize, updatedAt: Self.fixedNow,
            into: storage.rowStore)
        let stored = try await counts.load(modelID: trained.modelID, modelVersion: trained.modelVersion)
        #expect(stored?.counts == CorpusProviderCountsStore.invalidatedCountsSentinel)
        let fresh = RandomIndexingProvider()
        let found = try await counts.restoreCounts(
            into: fresh, modelID: trained.modelID, modelVersion: trained.modelVersion, from: storage.rowStore)
        #expect(found == false)
    }

    @Test func flush_with_clear_replaces_a_stored_invalidation_sentinel() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let trained = trainedRandomIndexing()
        try await counts.upsert(PersistedCounts(
            modelID: trained.modelID, modelVersion: trained.modelVersion,
            counts: CorpusProviderCountsStore.invalidatedCountsSentinel,
            documentCount: 1, vocabSize: 1, updatedAt: Self.fixedNow))
        try await counts.persistCounts(
            provider: trained, modelID: trained.modelID, modelVersion: trained.modelVersion,
            documentCount: 3, vocabSize: trained.countsVocabularySize, updatedAt: Self.fixedNow,
            into: storage.rowStore, clearsInvalidation: true)
        let fresh = RandomIndexingProvider()
        let found = try await counts.restoreCounts(
            into: fresh, modelID: trained.modelID, modelVersion: trained.modelVersion, from: storage.rowStore)
        #expect(found)
        #expect(fresh.serializeCounts() == trained.serializeCounts())
    }

    /// The public wrapper and the caller-handle seam, over ordinary rows, restore the same state.
    @Test func public_counts_restore_matches_the_restore_through_the_ordinary_row_store() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let trained = trainedRandomIndexing()
        try await counts.persistCounts(
            provider: trained, modelID: trained.modelID, modelVersion: trained.modelVersion,
            documentCount: 3, vocabSize: trained.countsVocabularySize, updatedAt: Self.fixedNow,
            into: storage.rowStore)

        let viaPublic = RandomIndexingProvider()
        let publicFound = try await counts.restoreCounts(
            into: viaPublic, modelID: trained.modelID, modelVersion: trained.modelVersion)
        let viaSeam = RandomIndexingProvider()
        let seamFound = try await counts.restoreCounts(
            into: viaSeam, modelID: trained.modelID, modelVersion: trained.modelVersion, from: storage.rowStore)
        #expect(publicFound)
        #expect(seamFound)
        #expect(viaPublic.serializeCounts() == trained.serializeCounts())
        #expect(viaSeam.serializeCounts() == viaPublic.serializeCounts())
    }

    @Test func public_counts_load_opens_no_transaction_and_matches_the_seam() async throws {
        let storage = try await Self.migratedStorage(CorpusProviderCountsStore.schemaDeclaration)
        let counts = CorpusProviderCountsStore(storage: storage)
        let trained = trainedRandomIndexing()
        try await counts.persistCounts(
            provider: trained, modelID: trained.modelID, modelVersion: trained.modelVersion,
            documentCount: 3, vocabSize: trained.countsVocabularySize, updatedAt: Self.fixedNow,
            into: storage.rowStore)
        storage.events.clear()
        let viaPublic = try await counts.load(modelID: trained.modelID, modelVersion: trained.modelVersion)
        let viaSeam = try await counts.load(
            modelID: trained.modelID, modelVersion: trained.modelVersion, from: storage.rowStore)
        #expect(viaPublic != nil)
        #expect(viaPublic?.counts == viaSeam?.counts)
        #expect(!storage.events.all.contains("transaction"))
    }
}
