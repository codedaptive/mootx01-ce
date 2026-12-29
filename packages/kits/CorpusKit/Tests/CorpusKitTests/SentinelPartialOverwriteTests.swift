// SentinelPartialOverwriteTests.swift
//
// The migration invalidation sentinel must survive every write path except the
// full-corpus retrain that is entitled to replace it.
//
// A flush must not overwrite the migration invalidation sentinel. The flush is
// skipped only when the in-memory accumulator is empty. After `mootx01 upgrade`
// writes the sentinel and before the queued full reindex runs, a single ingest
// fills the accumulator, so the guard must key on the sentinel instead.
//
// The migration keeps the old `doc_count` anchor. A partial overwrite would let
// a later population guard see a count equal to the active chunk count, accept
// the partial counts as complete, and publish a basis trained only on
// post-migration content.
//

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import CorpusKitProviders
@testable import CorpusKit
import CorpusKitTestSupport

@Suite("Sentinel survives partial persists", .serialized, .scratchDirectory)
struct SentinelPartialOverwriteTests {

    private let modelID = "random-indexing-v1"
    private let modelVersion = "1.1.0"
    private let now = Date(timeIntervalSince1970: 1_755_500_000)

    private func openStore() async throws -> (any Storage, CorpusProviderCountsStore) {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(
                url: TestScratch.directory
                    .appendingPathComponent("sentinel-partial-\(UUID().uuidString).sqlite3"))))
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        return (storage, CorpusProviderCountsStore(storage: storage))
    }

    /// Writes the post-migration row shape: the sentinel, with the OLD document
    /// count preserved as the migration leaves it. That preserved anchor is what
    /// later lets a partial blob look complete, so it belongs in the fixture.
    private func seedPostMigrationRow(
        _ store: CorpusProviderCountsStore, _ rowStore: any RowStore,
        preservedDocumentCount: Int = 5_000
    ) async throws {
        try await store.upsert(
            PersistedCounts(
                modelID: modelID, modelVersion: modelVersion,
                counts: Data(),                       // the invalidation sentinel
                documentCount: preservedDocumentCount, // anchor the migration keeps
                vocabSize: 40_000, updatedAt: now),
            into: rowStore)
    }

    private func storedCounts(_ store: CorpusProviderCountsStore) async throws -> Data? {
        try await store.load(modelID: modelID, modelVersion: modelVersion)?.counts
    }

    /// SPEC:1714; twin: rust/tests/corpus_counts_blob_sentinel_tests/sentinel_recovery.rs t2_sentinel_recovery_with_v4_term_residue.
    @Test func t2SentinelRecoveryWithV4TermResidue() async throws {
        let (storage, store) = try await openStore()
        defer { Task { await storage.close() } }
        try await seedPostMigrationRow(store, storage.rowStore, preservedDocumentCount: 10)
        try await store.replaceTermPayloads(
            modelID: modelID,
            terms: [("alpha", Data(repeating: 1, count: 8)), ("beta", Data(repeating: 2, count: 8))],
            into: storage.rowStore)
        #expect(try await store.loadTermPayloads(modelID: modelID).count == 2)

        let provider = RandomIndexingProvider()
        let restored = try await store.restoreCounts(
            into: provider, modelID: modelID, modelVersion: modelVersion)
        #expect(!restored)
        #expect(provider.countsVocabularySize == 0)
    }

    /// The reported case: one ingest lands between the migration and the queued
    /// reindex, so the accumulator holds a term. That must NOT be enough to
    /// replace the sentinel.
    @Test("a partial persist with terms accumulated leaves the sentinel intact")
    func partialPersistWithTermsPreservesSentinel() async throws {
        let (storage, store) = try await openStore()
        defer { Task { await storage.close() } }
        try await seedPostMigrationRow(store, storage.rowStore)

        let provider = RandomIndexingProvider()
        provider.accumulateTraining(texts: ["arrived after the migration"])
        #expect(provider.countsVocabularySize > 0,
                "fixture must have a non-empty accumulator or it tests the old case")

        try await store.persistCounts(
            provider: provider, modelID: modelID, modelVersion: modelVersion,
            documentCount: 1, vocabSize: provider.countsVocabularySize,
            updatedAt: now, into: storage.rowStore)

        let after = try await storedCounts(store)
        #expect(after.map(CorpusProviderCountsStore.isInvalidatedCounts) == true,
                """
                A partial persist replaced the invalidation sentinel. The next \
                restore will accept those counts as real and publish a basis \
                trained only on post-migration content.
                """)
    }

    /// The case the original guard did cover, kept so the fix cannot regress it.
    @Test("a persist with an empty accumulator leaves the sentinel intact")
    func emptyPersistPreservesSentinel() async throws {
        let (storage, store) = try await openStore()
        defer { Task { await storage.close() } }
        try await seedPostMigrationRow(store, storage.rowStore)

        try await store.persistCounts(
            provider: RandomIndexingProvider(), modelID: modelID,
            modelVersion: modelVersion, documentCount: 0, vocabSize: 0,
            updatedAt: now, into: storage.rowStore)

        let after = try await storedCounts(store)
        #expect(after.map(CorpusProviderCountsStore.isInvalidatedCounts) == true)
    }

    /// The full-corpus retrain is the one path entitled to clear the sentinel.
    /// Without this the fix would be indistinguishable from never clearing it,
    /// and the estate would never recover from the migration.
    @Test("the full-corpus retrain replaces the sentinel")
    func retrainClearsSentinel() async throws {
        let (storage, store) = try await openStore()
        defer { Task { await storage.close() } }
        try await seedPostMigrationRow(store, storage.rowStore)

        let provider = RandomIndexingProvider()
        provider.accumulateTraining(texts: ["rebuilt from the whole corpus"])

        try await store.persistCounts(
            provider: provider, modelID: modelID, modelVersion: modelVersion,
            documentCount: 5_000, vocabSize: provider.countsVocabularySize,
            updatedAt: now, into: storage.rowStore,
            clearsInvalidation: true)

        let after = try await storedCounts(store)
        #expect(after.map(CorpusProviderCountsStore.isInvalidatedCounts) == false,
                "the retrain must be able to replace the sentinel, or nothing ever can")
    }

    /// A provider key with NO sentinel is ordinary and must persist normally.
    /// Without this, a fix that refused every non-retrain write would pass every
    /// other test here while breaking incremental persistence outright.
    @Test("a store with no sentinel persists normally")
    func normalPersistUnaffected() async throws {
        let (storage, store) = try await openStore()
        defer { Task { await storage.close() } }
        try await store.upsert(
            PersistedCounts(
                modelID: modelID, modelVersion: modelVersion,
                counts: Data([0x01, 0x02]), documentCount: 1,
                vocabSize: 1, updatedAt: now),
            into: storage.rowStore)

        let provider = RandomIndexingProvider()
        provider.accumulateTraining(texts: ["ordinary incremental write"])

        try await store.persistCounts(
            provider: provider, modelID: modelID, modelVersion: modelVersion,
            documentCount: 2, vocabSize: provider.countsVocabularySize,
            updatedAt: now, into: storage.rowStore)

        let after = try await storedCounts(store)
        #expect(after != nil && after != Data([0x01, 0x02]),
                "an incremental persist on a normal row must still write")
    }
}
