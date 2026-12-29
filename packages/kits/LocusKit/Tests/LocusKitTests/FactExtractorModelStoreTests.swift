import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

@Suite("FactExtractorModelStore", .scratchDirectory)
struct FactExtractorModelStoreTests {
    private func row(_ recipeID: String, modelVersion: String = "r1") -> FactExtractorModelRow {
        FactExtractorModelRow(
            recipeID: recipeID, providerID: "test-provider", modelID: "test-model",
            modelVersion: modelVersion, schemaVersion: "kgfact-extraction-v1",
            extractorKind: "closure", maximumInputCharacters: 16_384,
            maximumFactsPerSource: 16)
    }

    @Test("upsert, activate, and read one active recipe")
    func upsertActivateReadBack() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        _ = try await DrawerStore(storage: storage, now: TestInstant.now)
        let registry = FactExtractorModelStore(storage: storage)

        #expect(try await registry.active() == nil)
        try await registry.upsert(row("apple-system-v1"))
        try await registry.upsert(row("nuextract-b1-q8-v1"))
        #expect(try await registry.active() == nil, "upsert never activates implicitly")

        _ = try await registry.activate(recipeID: "apple-system-v1")
        #expect(try await registry.active()?.recipeID == "apple-system-v1")
        _ = try await registry.activate(recipeID: "nuextract-b1-q8-v1")
        #expect(try await registry.all().filter(\.isActive).map(\.recipeID) == ["nuextract-b1-q8-v1"])

        try await registry.upsert(FactExtractorModelRow(
            recipeID: "nuextract-b1-q8-v1", providerID: "test-provider", modelID: "test-model",
            modelVersion: "r2", schemaVersion: "kgfact-extraction-v1", extractorKind: "closure",
            maximumInputCharacters: 32_768, maximumFactsPerSource: 24, isActive: true))
        #expect(try await registry.active()?.modelVersion == "r2")

        await #expect(throws: LocusKitError.self) {
            try await registry.activate(recipeID: "missing")
        }
        await #expect(throws: LocusKitError.self) {
            try await registry.upsert(row(""))
        }
    }

    @Test("debt and rejected counts are aggregates that equal the paged scan")
    func countsEqualThePagedScan() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let registry = FactExtractorModelStore(storage: storage)
        try await registry.upsert(row("apple-system-v1"))
        _ = try await registry.activate(recipeID: "apple-system-v1")
        func pagedDebt() async throws -> Int {
            var total = 0, cursor: String?
            while true {
                let page = try await store.factExtractionDebtBatch(limit: 2, afterDrawerID: cursor)
                if page.isEmpty { return total }
                cursor = page.last?.id; total += page.count
            }
        }
        let ids = (1...7).map { TestStorage.tid("count-\($0)") }
        for id in ids { try await store.addDrawer(sampleDrawer(id: id), now: TestInstant.now) }
        #expect(try await store.countFactExtractionDebt() == pagedDebt())
        #expect(try await store.countFactExtractionDebt() == 7)
        _ = try await store.setFactsExtracted(drawerId: ids[0], now: TestInstant.now)
        _ = try await store.setFactsExtracted(drawerId: ids[1], now: TestInstant.now)
        let content = try #require(try await store.getDrawer(id: ids[2])?.content)
        #expect(try await store.markFactExtractionRejected(sourceID: ids[2], expectedContent: content, recipeID: "apple-system-v1", now: TestInstant.now) == 1)
        #expect(try await store.countFactExtractionDebt() == pagedDebt())
        #expect(try await store.countFactExtractionDebt() == 4)
        #expect(try await store.countFactExtractionRejected() == 1)
    }

    @Test("activation and content writes maintain bit-28 extraction debt")
    func activationAndContentWriteMaintainDebt() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let registry = FactExtractorModelStore(storage: storage)
        try await registry.upsert(row("apple-system-v1"))
        try await registry.upsert(row("nuextract-b1-q8-v1"))

        let ids = [TestStorage.tid("fact-a"), TestStorage.tid("fact-b")]
        for id in ids { try await store.addDrawer(sampleDrawer(id: id), now: TestInstant.now) }
        #expect(try await store.countFactExtractionDebt() == 2)

        // A valid zero-fact extraction is settled by the bit, not a KGFact row.
        _ = try await store.setFactsExtracted(drawerId: ids[0], now: TestInstant.now)
        #expect(try await store.countFactExtractionDebt() == 1)
        #expect(try await store.getDrawer(id: ids[0])?.areFactsExtracted == true)

        let cleared = try await registry.activate(recipeID: "nuextract-b1-q8-v1")
        #expect(cleared == 1)
        #expect(try await store.countFactExtractionDebt() == 2)

        _ = try await store.setFactsExtracted(drawerId: ids[0], now: TestInstant.now)
        try await registry.upsert(FactExtractorModelRow(
            recipeID: "nuextract-b1-q8-v1", providerID: "replacement-provider",
            modelID: "replacement-model", modelVersion: "r2",
            schemaVersion: "kgfact-extraction-v2", extractorKind: "closure",
            maximumInputCharacters: 32_768, maximumFactsPerSource: 24,
            isActive: true))
        #expect(try await store.countFactExtractionDebt() == 2,
                "changing an active recipe identity clears bit 28")
        #expect(try await registry.all().filter(\.isActive).map(\.recipeID)
                == ["nuextract-b1-q8-v1"], "active upsert preserves a single active recipe")

        _ = try await store.setFactsExtracted(drawerId: ids[0], now: TestInstant.now)
        let inactive = FactExtractorModelRow(
            recipeID: "nuextract-b1-q8-v1", providerID: "replacement-provider",
            modelID: "replacement-model", modelVersion: "r2",
            schemaVersion: "kgfact-extraction-v2", extractorKind: "closure",
            maximumInputCharacters: 32_768, maximumFactsPerSource: 24,
            isActive: false)
        try await registry.upsert(inactive)
        #expect(try await store.countFactExtractionDebt() == 2,
                "changing recipe activation clears bit 28")

        _ = try await store.setFactsExtracted(drawerId: ids[0], now: TestInstant.now)
        _ = try await store.expungeGated(
            drawerId: ids[0], changedBy: "bilby", reason: "derived fact erasure",
            now: Date(timeIntervalSince1970: 1_700_000_001))
        #expect(try await store.getDrawer(id: ids[0])?.areFactsExtracted == false,
                "destructive content writes clear bit 28")
    }

    /// Settles a peer result this device accepted: bit 28 alone, under the
    /// guards of the reject mark.
    @Test("markFactExtractionSettled sets bit 28 alone, only for the active recipe and the current content")
    func markFactExtractionSettledIsGuarded() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let registry = FactExtractorModelStore(storage: storage)
        try await registry.upsert(row("apple-system-v1"))
        try await registry.upsert(row("nuextract-b1-q8-v1"))
        _ = try await registry.activate(recipeID: "apple-system-v1")
        let id = TestStorage.tid("fact-settled")
        let drawer = sampleDrawer(id: id)
        try await store.addDrawer(drawer, now: TestInstant.now)

        #expect(try await store.markFactExtractionSettled(sourceID: id, expectedContent: drawer.content,
            recipeID: "nuextract-b1-q8-v1", now: TestInstant.now) == nil, "an inactive recipe settles nothing")
        #expect(try await store.markFactExtractionSettled(sourceID: id, expectedContent: "other content",
            recipeID: "apple-system-v1", now: TestInstant.now) == nil, "changed content settles nothing")
        #expect(try await store.countFactExtractionDebt() == 1)
        #expect(try await store.markFactExtractionSettled(sourceID: id, expectedContent: drawer.content,
            recipeID: "apple-system-v1", now: TestInstant.now) == 1)
        let settled = try #require(try await store.getDrawers(ids: [id]).first)
        #expect(settled.areFactsExtracted && !settled.areFactsRejected, "bit 28 alone")
        #expect(try await store.countFactExtractionDebt() == 0)
        #expect(try await store.markFactExtractionSettled(sourceID: id, expectedContent: drawer.content,
            recipeID: "apple-system-v1", now: TestInstant.now) == 0, "already settled")
    }

    private func sampleDrawer(id: String) -> Drawer {
        Drawer(id: id, content: "Jack's birthday is June 20th.",
               parentNodeId: TestStorage.tid("room-facts"), addedBy: "bilby",
               filedAt: Date(timeIntervalSince1970: 1_700_000_000),
               embeddingModelID: "test-v1", udcCode: "001")
    }
}
