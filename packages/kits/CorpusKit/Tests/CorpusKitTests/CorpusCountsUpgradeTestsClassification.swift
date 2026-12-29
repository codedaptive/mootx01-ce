// Past 150 lines: the eight inspect and classification cases of CorpusCountsUpgrade on the shared retired-counts estates; delete and faults have their own files.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - Classification

@Suite("CorpusCountsUpgrade classification", .serialized, .scratchDirectory)
struct CorpusCountsUpgradeTestsClassification {

    @Test("inspect writes nothing, even when a frame is eligible",
          arguments: RetiredCountsBackend.allCases)
    func inspectWritesNothing(_ backend: RetiredCountsBackend) async throws {
        let inner = try await CorpusCountsUpgradeTestsFixture.openEstate(backend, label: "nowrite")
        defer { Task { await inner.close() } }
        try await CorpusCountsUpgradeTestsFixture.seedCounts(CorpusProviderCountsStore(storage: inner), inner.rowStore,
                             model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms"))
        let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
        faults.resetCounters()

        let report = try await CorpusProviderCountsStore(storage: storage)
            .inspectRetiredLegacyCounts()

        #expect(faults.outsideWrites == 0, "inspect must not write")
        #expect(report.observations.map(\.action) == [.wouldDelete])
    }

    @Test("public inspection projects raw counts with caching off and on and writes nothing")
    func cacheEnabledInspectionUsesRawProjection() async throws {
        let bytes = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        var reports: [CorpusCountsUpgradeReport] = []
        for cacheEnabled in [false, true] {
            let inner = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(),
                backend: .sqlite(url: TestScratch.directory.appendingPathComponent(
                    "retired-counts-cache-\(cacheEnabled).sqlite3")),
                cacheConfig: EstateCacheConfig(
                    enabled: cacheEnabled, ceilingBytes: 1_048_576, sensitivityThreshold: 2)))
            try await inner.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
            try await inner.migrate(to: BasisStore.schemaDeclaration)
            let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
            let store = CorpusProviderCountsStore(storage: storage)
            try await CorpusCountsUpgradeTestsFixture.seedCounts(store, storage.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: bytes)
            // Ownership depends on the raw key/frame, not this unrelated timestamp.
            let changed = try await storage.rowStore.update(
                table: "corpus_provider_counts", values: ["updated_at": .text("not-a-timestamp")],
                where: .eq(Column(table: "corpus_provider_counts", name: "model_id"), .text(CorpusCountsUpgradeTestsFixture.riModel)))
            #expect(changed == 1)
            let before = try await inner.rowStore.querySkipCorrupt(
                table: "corpus_provider_counts", where: nil,
                orderBy: CorpusCountsUpgradeTestsFixture.snapshotOrder(for: "corpus_provider_counts"), limit: nil, offset: nil,
                columns: ["model_id", "model_version", "counts"])
            #expect(before.skipped == 0)
            #expect(before.rows.count == 1)
            faults.resetCounters()

            let report = try await store.inspectRetiredLegacyCounts()
            reports.append(report)
            #expect(CorpusCountsUpgradeTestsFixture.action(of: report, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == .wouldDelete)
            #expect(faults.outsideWrites == 0)
            #expect(faults.insideWrites == 0)
            let after = try await inner.rowStore.querySkipCorrupt(
                table: "corpus_provider_counts", where: nil,
                orderBy: CorpusCountsUpgradeTestsFixture.snapshotOrder(for: "corpus_provider_counts"), limit: nil, offset: nil,
                columns: ["model_id", "model_version", "counts"])
            #expect(after.skipped == 0)
            #expect(after.rows.map(\.values) == before.rows.map(\.values))
            // A full read must still fail: inspection did not repair or rewrite metadata.
            await #expect(throws: StorageError.self) {
                _ = try await inner.rowStore.query(table: "corpus_provider_counts", where: nil)
            }
            await inner.close()
        }
        #expect(reports.count == 2)
        #expect(reports.first == reports.last)
    }

    @Test("observations are sorted by UTF-8 model key, whatever the insertion order")
    func observationsAreSortedByModelKey() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "order")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let rows = storage.rowStore
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms"))
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: "ppmi-v1", version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_foreign_ppmi_key"))
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("lsa_v1_stock_dense_indices"))

        let report = try await store.inspectRetiredLegacyCounts()

        #expect(report.observations.map(\.modelID) == [CorpusCountsUpgradeTestsFixture.lsaModel, "ppmi-v1", CorpusCountsUpgradeTestsFixture.riModel])
    }

    @Test("inspect is deterministic: two calls on an unchanged estate report equal values")
    func inspectIsDeterministic() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "determinism")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, storage.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms"))
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, storage.rowStore, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("lsa_v1_stock_dense_indices"))

        let first = try await store.inspectRetiredLegacyCounts()
        let second = try await store.inspectRetiredLegacyCounts()

        #expect(first == second)
    }

    @Test("referenceCount and retiredBasisRowCount count the exact key only")
    func countsAreExactKey() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "exactkey")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let rows = storage.rowStore
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms"))
        try await CorpusCountsUpgradeTestsFixture.seedReference(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", contentID: "doc-1")
        try await CorpusCountsUpgradeTestsFixture.seedReference(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", contentID: "doc-2")
        try await CorpusCountsUpgradeTestsFixture.seedReference(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.1", contentID: "doc-3")
        try await CorpusCountsUpgradeTestsFixture.seedReference(store, rows, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.0.0", contentID: "doc-4")
        try await CorpusCountsUpgradeTestsFixture.seedBasisPart(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", part: 0)
        try await CorpusCountsUpgradeTestsFixture.seedBasisPart(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", part: 1)
        try await CorpusCountsUpgradeTestsFixture.seedBasisPart(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.1", part: 0)
        try await CorpusCountsUpgradeTestsFixture.seedBasisPart(rows, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.0.0", part: 0)

        let report = try await store.inspectRetiredLegacyCounts()

        try #require(report.observations.count == 1)
        let observation = report.observations[0]
        #expect(observation.referenceCount == 2)
        #expect(observation.retiredBasisRowCount == 2)
        #expect(observation.classification == .mixed)
        #expect(observation.reason == .referencesPresent)
        #expect(observation.action == .unchanged)
    }

    @Test("an eligible frame with a live reference is mixed, is kept by delete, and reports referencesPresent")
    func referencedFrameIsMixed() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "mixed")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let rows = storage.rowStore
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)
        try await CorpusCountsUpgradeTestsFixture.seedReference(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", contentID: "doc-1")

        let inspected = try await store.inspectRetiredLegacyCounts()
        #expect(inspected.observations.map(\.classification) == [.mixed])
        #expect(inspected.observations.map(\.reason) == [.referencesPresent])
        #expect(inspected.observations.map(\.action) == [.unchanged])
        #expect(inspected.observations.map(\.referenceCount) == [1])

        let deleted = try await store.deleteRetiredLegacyCounts()
        #expect(deleted.observations.map(\.action) == [.unchanged])
        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == [blob])
        let refCount = try await rows.count(table: "corpus_provider_count_references", where: nil)
        #expect(refCount == 1)
    }

    @Test("invalid-field reference rows are counted, so they block deletion")
    func invalidReferencesStillCount() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "invalidrefs")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let rows = storage.rowStore
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)
        try await CorpusCountsUpgradeTestsFixture.seedReference(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", contentID: "doc-1")
        try await CorpusCountsUpgradeTestsFixture.seedInvalidReference(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0",
                                       contentID: "doc-bad-revision",
                                       revision: .text("one"), digest: .blob(Data()),
                                       updatedAt: .text("2026-13-45T99:99:99Z"))
        try await CorpusCountsUpgradeTestsFixture.seedInvalidReference(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0",
                                       contentID: "",
                                       revision: .int(-1), digest: .text(""),
                                       updatedAt: .text("not-a-date"))

        let inspected = try await store.inspectRetiredLegacyCounts()
        #expect(inspected.observations.map(\.referenceCount) == [3])
        #expect(inspected.observations.map(\.action) == [.unchanged])

        let deleted = try await store.deleteRetiredLegacyCounts()
        #expect(deleted.observations.map(\.action) == [.unchanged])
        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == [blob])
        // A count, not a snapshot: the invalid rows cannot be decoded, and they must still be there.
        let refCount = try await rows.count(table: "corpus_provider_count_references", where: nil)
        #expect(refCount == 3)
    }

    @Test("a malformed frame with references is preserved, and its references are counted")
    func malformedWithReferencesIsPreserved() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "malformedrefs")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let rows = storage.rowStore
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_truncated_last_byte")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)
        try await CorpusCountsUpgradeTestsFixture.seedReference(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", contentID: "doc-1")

        let inspected = try await store.inspectRetiredLegacyCounts()
        try #require(inspected.observations.count == 1)
        #expect(inspected.observations[0].classification == .preserved)
        #expect(inspected.observations[0].referenceCount == 1)
        #expect(inspected.observations[0].action == .unchanged)

        let deleted = try await store.deleteRetiredLegacyCounts()
        #expect(deleted.observations.map(\.action) == [.unchanged])
        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == [blob])
    }
}
