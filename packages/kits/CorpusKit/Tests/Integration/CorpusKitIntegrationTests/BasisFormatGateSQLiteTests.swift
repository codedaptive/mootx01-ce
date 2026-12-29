// BasisFormatGateSQLiteTests.swift
//
// The open-path format-version gate over a real SQLite estate: an estate whose
// persisted basis and counts rows were written by another codec generation
// (same provider magic, another format-version byte) must
//
//   1. open without error — the estate stays usable;
//   2. serve the affected slot UNTRAINED (the float lane reports the
//      structural opt-out), so vectors from another codec generation are never
//      matched against queries pooled by the current one;
//   3. refuse to restore the stale counts (`restoreCounts(into:)` returns
//      false, the same contract as the invalidation sentinel);
//   4. republish current-format basis and counts rows on the next retrain,
//      after which the float lane serves again.
//
// The stale rows are produced by rewriting a freshly trained estate's rows
// with the version byte changed, which is exactly the shape a pre-bump estate
// presents to this build. The test reopens one SQLite file several times, so
// it is an integration test; the pure framing rule is unit-tested in
// CorpusKitTests/BasisFormatGateTests.swift.

import CorpusKitTestSupport
import Testing
import Foundation
import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit

@Suite("BasisFormatGate SQLite", .serialized, .scratchDirectory)
struct BasisFormatGateSQLiteTests {

    private let docs: [String] = [
        "car engine",
        "dog animal",
    ]
    private let now = Date(timeIntervalSince1970: 1_700_000_000)
    private let modelID = "random-indexing-v1"
    private let modelVersion = "1.1.0"

    private func scratchURL() -> URL {
        TestScratch.directory
            .appendingPathComponent("corpuskit-format-gate-\(UUID().uuidString).sqlite3")
    }

    /// Real SQLite, so the persist → reopen path reads the rows back the way an
    /// estate on disk presents them.
    private func storage(at url: URL) async throws -> any Storage {
        try await runBlockingTestWork {
            try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        }
    }

    /// A fresh instance over the file with the basis and counts declarations
    /// registered on it through `openExisting` (S-205: a declaration lives on
    /// the instance that registered it, and `Corpus.init` migrated both schemas
    /// on its own instance). No DDL and no ledger write.
    private func declaredStoreStorage(at url: URL) async throws -> any Storage {
        let storage = try await storage(at: url)
        try await storage.openExisting(schema: BasisStore.schemaDeclaration)
        try await storage.openExisting(schema: CorpusProviderCountsStore.schemaDeclaration)
        return storage
    }

    private func riCorpus(at url: URL) async throws -> Corpus {
        try await Corpus(storage: try await storage(at: url),
                         model: .randomIndexing(provider: RandomIndexingProvider()))
    }

    @Test("a basis and counts row under another format version open untrained; reindex republishes current rows")
    func staleFormatOpensUntrainedAndReindexRepublishes() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let url = scratchURL()

            // 1. Train and persist a current-format basis + counts. One batch
            //    trains the first basis once on every document; single ingests
            //    would also train on the first and retrain at each doubling.
            do {
                let corpus = try await riCorpus(at: url)
                try await corpus.ingestBatch(docs.enumerated().map { i, doc in
                    (text: doc, sourceID: "doc-\(i)", now: now)
                })
                // ingestBatch trains and persists the basis and counts, so no
                // reindex is needed before their frames are rewritten.
                // A trained basis embeds the probe; an untrained slot returns [].
                let trained = try await corpus.embedFloat("car engine")
                #expect(!trained.isEmpty, "a trained corpus must embed through its basis")
            }

            // 2. Rewrite both rows under the previous format version — the
            //    shape an estate written by the earlier codec presents.
            let staleVersion: UInt8 = basisFormatVersion &- 1
            do {
                let storage = try await declaredStoreStorage(at: url)
                let basisStore = BasisStore(storage: storage)
                let persisted = try #require(try await basisStore.load(modelID: modelID, modelVersion: modelVersion))
                var basisBytes = [UInt8](persisted.basis)
                basisBytes[4] = staleVersion
                try await basisStore.upsert(PersistedBasis(
                    modelID: modelID, modelVersion: modelVersion,
                    basis: Data(basisBytes),
                    trainedAt: persisted.trainedAt,
                    trainedChunkCount: persisted.trainedChunkCount))

                let countsStore = CorpusProviderCountsStore(storage: storage)
                let counts = try #require(try await countsStore.load(modelID: modelID, modelVersion: modelVersion))
                var countsBytes = [UInt8](counts.counts)
                countsBytes[4] = staleVersion
                try await countsStore.upsert(PersistedCounts(
                    modelID: modelID, modelVersion: modelVersion,
                    counts: Data(countsBytes),
                    documentCount: counts.documentCount,
                    vocabSize: counts.vocabSize,
                    updatedAt: counts.updatedAt))

                // 3. The counts gate on its own: a fresh provider refuses the
                //    stale row with `false` (the sentinel contract), not a throw.
                let restored = try await countsStore.restoreCounts(
                    into: RandomIndexingProvider(), modelID: modelID, modelVersion: modelVersion)
                #expect(restored == false, "a stale-format counts row restores as 'no counts'")
            }

            // Reopen over the same file: the slot must open untrained.
            let reopened = try await riCorpus(at: url)
            let untrained = try await reopened.embedFloat("car engine")
            #expect(untrained.isEmpty,
                    "a stale-format basis must open the slot untrained (empty embedding); got \(untrained.count) dims")

            // 4. The retrain republishes current-format rows and the lane serves.
            try await reopened.reindex(now: now)
            let storage = try await declaredStoreStorage(at: url)
            let republished = try #require(try await BasisStore(storage: storage)
                .load(modelID: modelID, modelVersion: modelVersion))
            #expect(BasisBlobFrame.formatVersion(of: republished.basis) == basisFormatVersion,
                    "reindex must republish the basis in the current format")
            let countsAfter = try #require(try await CorpusProviderCountsStore(storage: storage)
                .load(modelID: modelID, modelVersion: modelVersion))
            #expect(BasisBlobFrame.formatVersion(of: countsAfter.counts) == basisFormatVersion,
                    "reindex must republish the counts in the current format")
            let retrained = try await reopened.embedFloat("car engine")
            #expect(!retrained.isEmpty, "after the retrain the basis must embed again")
        }
    }
}
