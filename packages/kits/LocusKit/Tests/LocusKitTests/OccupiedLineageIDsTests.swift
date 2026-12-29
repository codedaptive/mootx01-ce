import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

/// `DrawerStore.occupiedLineageIDs(among:)`: the indexed lookup of
/// just the asked lineages. Covers which rows count (every row: active at every
/// trust and sensitivity tier, withdrawn at every tier, erased, absorbed), the
/// chunk boundary of the bounded `IN` lists, and the rows-read seam that
/// proves the cost follows the asked lineages, not the estate. The tests run on
/// SQLite; one repeats the active, requires-confirmation, secret and erased
/// kinds on in-memory storage.
@Suite("OccupiedLineageIDsTests — indexed lineage lookup", .scratchDirectory)
struct OccupiedLineageIDsTests {

    private func makeStore() async throws -> (DrawerStore, URL) {
        let name = "locuskit-occupied-test-\(UUID().uuidString).sqlite"
        let url = TestScratch.directory.appendingPathComponent(name)
        return (try await DrawerStore(storage: TestStorage.sqlite(url), now: now), url)
    }

    /// Makes a store backed by in-memory storage.
    private func makeInMemoryStore() async throws -> DrawerStore {
        try await DrawerStore(storage: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            now: now)
    }

    private let now = Date(timeIntervalSince1970: 1_000_000)

    /// One drawer on its own lineage with the given bitmaps.
    private func drawer(
        _ id: String, lineage: UUID, adjective: Int64 = 0, operational: Int64 = 0,
        tombstoned: Bool = false
    ) -> Drawer {
        Drawer(
            id: TestStorage.tid(id), content: "content \(id)", parentNodeId: "test-parent",
            addedBy: "test", filedAt: Date(timeIntervalSince1970: 1_000_000),
            embeddingModelID: "test-model-v1",
            tombstonedAt: tombstoned ? Date(timeIntervalSince1970: 1_000_100) : nil,
            adjectiveBitmap: adjective, operationalBitmap: operational,
            lineageID: lineage)
    }

    @Test("in-memory lookup counts active, requires-confirmation, secret and erased rows")
    func occupiedLineageIDsCountsEveryRowKindOnInMemoryStorage() async throws {
        let store = try await makeInMemoryStore()
        let active = UUID(), confirm = UUID(), secret = UUID(), erased = UUID(), absent = UUID()
        try await store.addDrawer(drawer("im-active", lineage: active), now: now)
        try await store.addDrawer(drawer("im-confirm", lineage: confirm, adjective: Int64(4) << 18), now: now)
        try await store.addDrawer(drawer(
            "im-secret", lineage: secret, adjective: Int64(AdjectiveSensitivity.secret.rawValue) << 6), now: now)
        try await store.addDrawer(drawer("im-erased", lineage: erased, tombstoned: true), now: now)

        // The in-memory lookup must match these row states and exclude the absent lineage.
        let result = try await store.occupiedLineageIDs(among: [active, confirm, secret, erased, absent])
        #expect(result.lineageIDs == [active, confirm, secret, erased])
        #expect(result.rowsRead == 4, "one row per present lineage; none for the absent one")
    }

    @Test("every row kind blocks: active, requires-confirmation, secret, withdrawn (any tier), erased, absorbed")
    func everyRowCounts() async throws {
        let (store, url) = try await makeStore()
        let active = UUID(), confirm = UUID(), secret = UUID()
        let withdrawn = UUID(), erased = UUID(), absorbed = UUID(), absent = UUID()
        let wRestricted = UUID(), wSecret = UUID(), wUntrusted = UUID()
        try await store.addDrawer(drawer("a", lineage: active), now: TestInstant.now)
        // trust field = bits 18-23; raw 4 is the requiresConfirmation floor.
        try await store.addDrawer(drawer("b", lineage: confirm, adjective: Int64(4) << 18), now: TestInstant.now)
        // sensitivity field = bits 6-11.
        try await store.addDrawer(drawer(
            "c", lineage: secret, adjective: Int64(AdjectiveSensitivity.secret.rawValue) << 6), now: TestInstant.now)
        // A row arrives at withdrawn (cluster B) through the verb, never at insert.
        try await store.addDrawer(drawer("d", lineage: withdrawn), now: TestInstant.now)
        try await store.mutateState(
            drawerId: TestStorage.tid("d"), to: .withdrawn, via: .retract, changedBy: "test", now: TestInstant.now)
        // Withdrawn rows above the default sensitivity ceiling or below the
        // default trust floor block too: every row blocks.
        for (name, lineage, adjective) in [
            ("wr", wRestricted, Int64(AdjectiveSensitivity.restricted.rawValue) << 6),
            ("ws", wSecret, Int64(AdjectiveSensitivity.secret.rawValue) << 6),
            ("wu", wUntrusted, Int64(4) << 18),
        ] {
            try await store.addDrawer(drawer(name, lineage: lineage, adjective: adjective), now: TestInstant.now)
            try await store.mutateState(
                drawerId: TestStorage.tid(name), to: .withdrawn, via: .retract, changedBy: "test", now: TestInstant.now)
        }
        try await store.addDrawer(drawer("e", lineage: erased, tombstoned: true), now: TestInstant.now)
        try await store.addDrawer(drawer(
            "f", lineage: absorbed, operational: DrawerFeatureFlags.representedByVague.rawValue), now: TestInstant.now)

        let result = try await store.occupiedLineageIDs(
            among: [active, confirm, secret, withdrawn, wRestricted, wSecret, wUntrusted,
                    erased, absorbed, absent])
        #expect(result.lineageIDs == [
            active, confirm, secret, withdrawn, wRestricted, wSecret, wUntrusted, erased, absorbed])
        #expect(result.rowsRead == 9, "one row per asked lineage that exists; none for the absent one")
    }

    @Test("rows read follow the asked lineages, not the estate size")
    func costIsOrderOfAsked() async throws {
        let (store, url) = try await makeStore()
        var asked: [UUID] = []
        for i in 0..<60 {
            let lineage = UUID()
            if i < 3 { asked.append(lineage) }
            try await store.addDrawer(drawer("n\(i)", lineage: lineage), now: TestInstant.now)
        }
        let result = try await store.occupiedLineageIDs(among: asked)
        #expect(result.lineageIDs == Set(asked))
        #expect(result.rowsRead == 3, "3 asked lineages in a 60-drawer estate read 3 rows, not 60")
        let none = try await store.occupiedLineageIDs(among: [UUID(), UUID()])
        #expect(none.lineageIDs.isEmpty)
        #expect(none.rowsRead == 0)
    }

    @Test("an ask larger than one IN-list chunk still finds a lineage in every chunk")
    func askSpansChunks() async throws {
        let (store, url) = try await makeStore()
        // 1,200 distinct lineages are 2,400 bound spellings: three statements.
        let asked = (0..<1_200).map { _ in UUID() }
        let first = asked[0], middle = asked[600], last = asked[1_199]
        try await store.addDrawer(drawer("first", lineage: first), now: TestInstant.now)
        try await store.addDrawer(drawer("middle", lineage: middle), now: TestInstant.now)
        try await store.addDrawer(drawer("last", lineage: last, tombstoned: true), now: TestInstant.now)
        let result = try await store.occupiedLineageIDs(among: asked)
        #expect(result.lineageIDs == [first, middle, last])
        #expect(result.rowsRead == 3)
    }

    @Test("drawers(carryingLineages:) returns the hydrated rows of the asked lineages, whatever their state")
    func carryingLineagesReturnsHydratedRows() async throws {
        let (store, url) = try await makeStore()
        let live = UUID(), erased = UUID(), other = UUID(), absent = UUID()
        try await store.addDrawer(drawer("live", lineage: live), now: TestInstant.now)
        try await store.addDrawer(drawer("erased", lineage: erased, tombstoned: true), now: TestInstant.now)
        try await store.addDrawer(drawer("other", lineage: other), now: TestInstant.now)
        let rows = try await store.drawers(carryingLineages: [live, erased, absent])
        #expect(Set(rows.map(\.id)) == [TestStorage.tid("live"), TestStorage.tid("erased")])
        // Content rides along (full hydration): the resume check compares it.
        #expect(rows.first { $0.lineageID == live }?.content == "content live")
        #expect(rows.first { $0.lineageID == erased }?.tombstonedAt != nil)
        #expect(try await store.drawers(carryingLineages: []).isEmpty)
    }

    @Test("drawers(carryingLineages:) finds a row in every IN-list chunk")
    func carryingLineagesSpansChunks() async throws {
        let (store, url) = try await makeStore()
        let asked = (0..<1_200).map { _ in UUID() }
        try await store.addDrawer(drawer("first", lineage: asked[0]), now: TestInstant.now)
        try await store.addDrawer(drawer("middle", lineage: asked[600]), now: TestInstant.now)
        try await store.addDrawer(drawer("last", lineage: asked[1_199]), now: TestInstant.now)
        let rows = try await store.drawers(carryingLineages: asked)
        #expect(Set(rows.map(\.lineageID)) == [asked[0], asked[600], asked[1_199]])
    }
}
