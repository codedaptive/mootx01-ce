// Past 150 lines: the eleven fault cases of CorpusCountsUpgrade, each one injected failure and the typed error and kept rows it must give.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing

@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - Faults

@Suite("CorpusCountsUpgrade faults", .serialized, .scratchDirectory)
struct CorpusCountsUpgradeTestsFault {

    @Test("a missing counts schema is a typed storeUnavailable for both entry points")
    func missingCountsSchemaIsStoreUnavailable() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "nocounts", counts: false)
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)

        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("inspect without the counts schema") {
            try await store.inspectRetiredLegacyCounts()
        }
        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("delete without the counts schema") {
            try await store.deleteRetiredLegacyCounts()
        }
    }

    @Test("a missing basis schema is a typed storeUnavailable, and the counts row survives")
    func missingBasisSchemaIsStoreUnavailable() async throws {
        let storage = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "nobasis", basis: false)
        defer { Task { await storage.close() } }
        let store = CorpusProviderCountsStore(storage: storage)
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(store, storage.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)

        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("inspect without the basis schema") {
            try await store.inspectRetiredLegacyCounts()
        }
        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("delete without the basis schema") {
            try await store.deleteRetiredLegacyCounts()
        }
        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(storage.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == [blob])
    }

    @Test("a skipped projected counts row is fatal, never a partial report")
    func skippedProjectedCountsRowIsFatal() async throws {
        let inner = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "skipped-counts")
        defer { Task { await inner.close() } }
        try await CorpusCountsUpgradeTestsFixture.seedCounts(CorpusProviderCountsStore(storage: inner), inner.rowStore,
                             model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms"))
        let before = try await CorpusCountsUpgradeTestsFixture.snapshot(inner.rowStore, table: "corpus_provider_counts")
        let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
        faults.skippedCountsRows = 1
        let store = CorpusProviderCountsStore(storage: storage)
        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("inspect skipped counts row") {
            try await store.inspectRetiredLegacyCounts()
        }
        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("delete skipped counts row") {
            try await store.deleteRetiredLegacyCounts()
        }
        #expect(faults.outsideWrites == 0)
        #expect(faults.insideWrites == 0)
        #expect(try await CorpusCountsUpgradeTestsFixture.snapshot(inner.rowStore, table: "corpus_provider_counts") == before)
    }

    @Test("a read failure during inspect is a typed storeUnavailable")
    func readFailureDuringInspectIsStoreUnavailable() async throws {
        let inner = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "readfail")
        defer { Task { await inner.close() } }
        try await CorpusCountsUpgradeTestsFixture.seedCounts(CorpusProviderCountsStore(storage: inner), inner.rowStore,
                             model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0",
                             bytes: try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms"))
        let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
        faults.outsideReadFailure = "corpus_provider_counts"

        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("inspect with a failing counts read") {
            try await CorpusProviderCountsStore(storage: storage).inspectRetiredLegacyCounts()
        }
    }

    @Test("a read failure inside the delete transaction is fatal and keeps the row")
    func readFailureInsideDeleteKeepsRow() async throws {
        let inner = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "insidereadfail")
        defer { Task { await inner.close() } }
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(CorpusProviderCountsStore(storage: inner), inner.rowStore,
                             model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)
        let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
        faults.insideReadFailure = "corpus_provider_counts"

        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("delete with a failing in-transaction read") {
            try await CorpusProviderCountsStore(storage: storage).deleteRetiredLegacyCounts()
        }
        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(inner.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == [blob])
    }

    @Test("an error from the in-transaction delete is fatal and keeps the row")
    func deleteErrorKeepsRow() async throws {
        let inner = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "deleteerr")
        defer { Task { await inner.close() } }
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(CorpusProviderCountsStore(storage: inner), inner.rowStore,
                             model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)
        let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
        faults.insideDeleteFails = true

        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("delete whose in-transaction delete fails") {
            try await CorpusProviderCountsStore(storage: storage).deleteRetiredLegacyCounts()
        }
        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(inner.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == [blob])
    }

    @Test("an affected count of zero is fatal and keeps the row")
    func affectedCountZeroIsFatal() async throws {
        let inner = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "zeroaffected")
        defer { Task { await inner.close() } }
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(CorpusProviderCountsStore(storage: inner), inner.rowStore,
                             model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)
        let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
        faults.deleteFault = .reportZeroWithoutDeleting

        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("delete reporting zero affected rows") {
            try await CorpusProviderCountsStore(storage: storage).deleteRetiredLegacyCounts()
        }
        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(inner.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == [blob])
    }

    @Test("an affected count of two is fatal, and the delete rolls back")
    func affectedCountTwoIsFatalAndRollsBack() async throws {
        let inner = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "twoaffected")
        defer { Task { await inner.close() } }
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(CorpusProviderCountsStore(storage: inner), inner.rowStore,
                             model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)
        let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
        faults.deleteFault = .reportTwoAfterDelete

        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("delete reporting two affected rows") {
            try await CorpusProviderCountsStore(storage: storage).deleteRetiredLegacyCounts()
        }
        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(inner.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == [blob])
    }

    @Test("a failed absence check is fatal: a row that reports one affected but remains is kept")
    func absenceCheckFailureIsFatal() async throws {
        let inner = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "absence")
        defer { Task { await inner.close() } }
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(CorpusProviderCountsStore(storage: inner), inner.rowStore,
                             model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)
        let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
        faults.deleteFault = .reportOneWithoutDeleting

        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("delete whose row is still present afterwards") {
            try await CorpusProviderCountsStore(storage: storage).deleteRetiredLegacyCounts()
        }
        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(inner.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == [blob])
    }

    @Test("a commit-boundary fault rolls back the completed delete body",
          arguments: RetiredCountsBackend.allCases)
    func commitFailureRollsBack(_ backend: RetiredCountsBackend) async throws {
        let inner = try await CorpusCountsUpgradeTestsFixture.openEstate(backend, label: "commitfail")
        defer { Task { await inner.close() } }
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        try await CorpusCountsUpgradeTestsFixture.seedCounts(CorpusProviderCountsStore(storage: inner), inner.rowStore,
                             model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)
        let before = try await CorpusCountsUpgradeTestsFixture.snapshot(inner.rowStore, table: "corpus_provider_counts")
        let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
        faults.commitFails = true

        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("delete whose completed transaction body cannot commit") {
            try await CorpusProviderCountsStore(storage: storage).deleteRetiredLegacyCounts()
        }

        #expect(faults.insideWrites == 1, "the delete body must run before the injected fault")
        let after = try await CorpusCountsUpgradeTestsFixture.snapshot(inner.rowStore, table: "corpus_provider_counts")
        #expect(after == before)
    }

    @Test("a read failure after the delete is fatal, rolls the delete back, and keeps every table")
    func readAfterDeleteFailureRollsBack() async throws {
        let inner = try await CorpusCountsUpgradeTestsFixture.openEstate(.sqlite, label: "verifyfail")
        defer { Task { await inner.close() } }
        let blob = try CorpusCountsUpgradeTestsFixture.fixtureData("ri_v1_stock_two_terms")
        let seeding = CorpusProviderCountsStore(storage: inner)
        try await CorpusCountsUpgradeTestsFixture.seedCounts(seeding, inner.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0", bytes: blob)
        try await CorpusCountsUpgradeTestsFixture.seedReference(seeding, inner.rowStore, model: CorpusCountsUpgradeTestsFixture.lsaModel, version: "1.1.0",
                                contentID: "doc-9")
        try await CorpusCountsUpgradeTestsFixture.seedTermSideRows(inner.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0")
        let refsBefore = try await CorpusCountsUpgradeTestsFixture.snapshot(inner.rowStore, table: "corpus_provider_count_references")
        let vocabBefore = try await CorpusCountsUpgradeTestsFixture.snapshot(inner.rowStore, table: "corpus_provider_vocab")
        let (storage, faults) = CorpusCountsUpgradeTestsFixture.faultyEstate(inner)
        faults.failCountsReadAfterDelete = true

        await CorpusCountsUpgradeTestsFixture.expectStoreUnavailable("delete whose post-delete read fails") {
            try await CorpusProviderCountsStore(storage: storage).deleteRetiredLegacyCounts()
        }

        #expect(try await CorpusCountsUpgradeTestsFixture.countsBlobs(inner.rowStore, model: CorpusCountsUpgradeTestsFixture.riModel, version: "1.0.0") == [blob])
        let refsAfter = try await CorpusCountsUpgradeTestsFixture.snapshot(inner.rowStore, table: "corpus_provider_count_references")
        #expect(refsAfter == refsBefore)
        let vocabAfter = try await CorpusCountsUpgradeTestsFixture.snapshot(inner.rowStore, table: "corpus_provider_vocab")
        #expect(vocabAfter == vocabBefore)
    }
}
