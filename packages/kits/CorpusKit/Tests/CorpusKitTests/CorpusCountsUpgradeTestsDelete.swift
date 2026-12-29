// Past 150 lines: the eight delete cases of CorpusCountsUpgrade, each checking what one delete removes or keeps; classification and faults have their own files.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - Delete

@Suite("CorpusCountsUpgrade delete", .serialized, .scratchDirectory)
struct CorpusCountsUpgradeTestsDelete {

    @Test("delete removes exactly the eligible rows and changes no other table",
          arguments: RetiredCountsBackend.allCases)
    func deleteRemovesOnlyEligibleRows(_ backend: RetiredCountsBackend) async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(backend, label: "eligible")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let rows = storage.rowStore
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms"))
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("lsa_v1_stock_dense_indices"))
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.1",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_key_1_0_1"))
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.1.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("lsa_current_v2_identity_1_1_0"))
        try await CorpusCountsUpgradeTestsFixture.seedReference(store, rows, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.1.0", contentID: "doc-9")
        try await CorpusCountsUpgradeTestsFixture.seedBasisPart(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", part: 0)
        try await CorpusCountsUpgradeTestsFixture.seedBasisPart(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", part: 1)
        try await CorpusCountsUpgradeTestsFixture.seedTermSideRows(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0")

        let countsBefore = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_counts")
        let basisBefore = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_basis")
        let vocabBefore = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_vocab")
        let dictionaryBefore = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_term_dictionary")
        let payloadBefore = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_term_payload")
        let refsBefore = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_count_references")

        let report = try await store.deleteRetiredLegacyCounts()

        #expect(CorpusCountsUpgradeTestsFixture.action(of: report, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == .deleted)
        #expect(CorpusCountsUpgradeTestsFixture.action(of: report, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.0.0") == .deleted)
        #expect(CorpusCountsUpgradeTestsFixture.action(of: report, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.1") == .unchanged)
        #expect(CorpusCountsUpgradeTestsFixture.action(of: report, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.1.0") == .unchanged)

        let countsAfter = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_counts")
        let expectedCounts = countsBefore.filter { row in
            !(CorpusCountsUpgradeTestsFixture.rowIsKey(row, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0")
                || CorpusCountsUpgradeTestsFixture.rowIsKey(row, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.0.0"))
        }
        #expect(countsAfter == expectedCounts)
        let basisAfter = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_basis")
        #expect(basisAfter == basisBefore, "basis rows must survive")
        let vocabAfter = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_vocab")
        #expect(vocabAfter == vocabBefore, "vocabulary rows must survive")
        let dictionaryAfter = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_term_dictionary")
        #expect(dictionaryAfter == dictionaryBefore, "term dictionary must survive")
        let payloadAfter = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_term_payload")
        #expect(payloadAfter == payloadBefore, "term payload must survive")
        let refsAfter = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_count_references")
        #expect(refsAfter == refsBefore, "references must survive")
    }

    @Test("a reference added after inspect is seen by delete, which keeps the row")
    func deleteReclassifiesAReferenceAddedAfterInspect() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "lateref")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let rows = storage.rowStore
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)

        let inspected = try await store.inspectRetiredLegacyCounts()
        #expect(inspected.observations.map(\.action) == [.wouldDelete])

        try await CorpusCountsUpgradeTestsFixture.seedReference(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", contentID: "late-doc")

        let deleted = try await store.deleteRetiredLegacyCounts()
        try #require(deleted.observations.count == 1)
        #expect(deleted.observations[0].classification == .mixed)
        #expect(deleted.observations[0].reason == .referencesPresent)
        #expect(deleted.observations[0].action == .unchanged)
        #expect(deleted.observations[0].referenceCount == 1)
        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == [blob])
    }

    @Test("a candidate replaced after inspect is classified from its replacement bytes")
    func deleteReclassifiesAReplacedCandidateAfterInspect() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "replaced")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let rows = storage.rowStore
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("lsa_v1_stock_dense_indices"))

        let inspected = try await store.inspectRetiredLegacyCounts()
        #expect(inspected.observations.map(\.action) == [.wouldDelete])

        let replacement = try CorpusCountsUpgradeTestsFixture.fixtureData("lsa_v2_identity_1_0_0_exact_version")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.0.0", bytes: replacement)

        let deleted = try await store.deleteRetiredLegacyCounts()
        try #require(deleted.observations.count == 1)
        #expect(deleted.observations[0].classification == .preserved)
        #expect(deleted.observations[0].action == .unchanged)
        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(rows, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.0.0") == [replacement])
    }

    @Test("delete runs in exactly one serializable transaction, and writes only inside it")
    func deleteUsesOneSerializableTransaction() async throws {
        let inner = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "serializable")
        defer { Task { await inner.close() } }
        try await CorpusCountsUpgradeTestsFixture.seedCounts(CorpusProviderCountsStore(storage: inner), inner.rowStore,
                             model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms"))
        let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
        faults.resetCounters()

        _ = try await CorpusProviderCountsStore(storage: storage).deleteRetiredLegacyCounts()

        #expect(faults.isolations == [.serializable])
        #expect(faults.outsideWrites == 0, "every write must ride the transaction")
        #expect(faults.insideWrites >= 1)
    }

    @Test("preserved rows survive delete byte for byte, and no owned row is deleted without cause")
    func preservedRowsSurviveByteForByte() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "preserved")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let rows = storage.rowStore
        let preserved: [(model: String, version: String, fixture: String)] = [
            (CorpusCountsUpgradeTestsFixture.riModel, "1.0.1", "ri_v1_key_1_0_1"),
            (CorpusCountsUpgradeTestsFixture.lsaModel, "1.0.1", "lsa_v1_key_1_0_1"),
            (CorpusCountsUpgradeTestsFixture.riModel, "1.1.0", "ri_current_v2_identity_1_1_0"),
            (CorpusCountsUpgradeTestsFixture.lsaModel, "1.1.0", "lsa_current_v2_identity_1_1_0"),
            ("ppmi-v1", "1.0.0", "ri_v1_foreign_ppmi_key"),
            (CorpusCountsUpgradeTestsFixture.riModel, "1.0.0", "ri_v1_zero_byte_sentinel"),
            (CorpusCountsUpgradeTestsFixture.lsaModel, "1.0.0", "lsa_v1_duplicate_index"),
        ]
        for entry in preserved {
            try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: entry.model, version: entry.version,
                                 bytes: try CorpusCountsUpgradeTestsFixture.fixtureData(entry.fixture))
        }
        // Ownership is independent of growth anchors and forward-compatible ext.
        // Retention must not rewrite them through PersistedCounts.
        _ = try await rows.update(
            table: "corpus_provider_counts",
            values: ["doc_count": .int(-7), "vocab_size": .int(19),
                     "ext": .text(#"{"foreign":{"flags":[1,2],"note":"retain"}}"#)],
            where: .isTrue)
        let before = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_counts")

        let report = try await store.deleteRetiredLegacyCounts()

        #expect(report.observations.count == preserved.count)
        let allPreserved = report.observations.allSatisfy { $0.classification == .preserved }
        let allUnchanged = report.observations.allSatisfy { $0.action == .unchanged }
        #expect(allPreserved)
        #expect(allUnchanged)
        let after = try await CorpusCountsUpgradeTestsFixture.snapshot(rows, table: "corpus_provider_counts")
        #expect(after == before)
    }

    @Test("the integrity runner is clean after delete removes an eligible row")
    func integrityRunnerIsCleanAfterEligibleDelete() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "integrity")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let rows = storage.rowStore
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("lsa_v1_stock_dense_indices"))
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.1.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_current_v2_identity_1_1_0"))
        try await CorpusCountsUpgradeTestsFixture.seedReference(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.1.0", contentID: "doc-9")

        _ = try await store.deleteRetiredLegacyCounts()

        try await CountsIntegrityRunner(rowStore: rows, label: "retired-upgrade-eligible")
            .verifyIntegrity()
    }

    @Test("the integrity runner is clean when a mixed row is kept")
    func integrityRunnerIsCleanWhenAMixedRowIsKept() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "integritymixed")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let rows = storage.rowStore
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms"))
        try await CorpusCountsUpgradeTestsFixture.seedReference(store, rows, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", contentID: "doc-1")

        _ = try await store.deleteRetiredLegacyCounts()

        try await CountsIntegrityRunner(rowStore: rows, label: "retired-upgrade-mixed")
            .verifyIntegrity()
    }

    @Test("with no retired rows, inspect and delete return empty reports without throwing")
    func emptyEstateIsSilent() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "empty")
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)

        let inspected = try await store.inspectRetiredLegacyCounts()
        let deleted = try await store.deleteRetiredLegacyCounts()

        #expect(inspected.observations.isEmpty)
        #expect(deleted.observations.isEmpty)
    }
}
