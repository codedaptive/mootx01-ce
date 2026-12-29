import Foundation
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

/// S-3 protects the row, not only the accepted state (LOCUSKIT_SPEC § S-3
/// protects the row). A
/// drawer that was ever accepted is never expunged: leaving accepted by
/// contest, supersede or withdraw does not open the erase. "Ever accepted" is
/// the sticky operational bit 31 (`DrawerFeatureFlags.everAccepted`) or the
/// row's audit trail (an event whose before or after state is accepted), so a
/// row accepted before the bit existed is covered too.
@Suite("Expunge refuses a drawer that was ever accepted", .scratchDirectory)
struct ExpungeEverAcceptedTests {

    private func t(_ epoch: TimeInterval) -> Date { Date(timeIntervalSince1970: epoch) }

    private func makeStore() async throws -> (DrawerStore, URL) {
        let url = TestScratch.directory
            .appendingPathComponent("locuskit-ever-accepted-\(UUID().uuidString).sqlite")
        return (try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now), url)
    }

    private static let target = "a1a1a1a1-a1a1-4a1a-8a1a-a1a1a1a1a1a1"
    private static let head = "b2b2b2b2-b2b2-4b2b-8b2b-b2b2b2b2b2b2"

    /// A drawer at trust canonical (raw 3 at shift 18), so S-1 admits accepted.
    private func drawer(_ id: String, lineage: UUID = UUID(), filedAt: TimeInterval = 1_700_000_000) -> Drawer {
        Drawer(id: id, content: "content-\(id)", parentNodeId: "test-parent", addedBy: "test",
               filedAt: t(filedAt), embeddingModelID: "minilm-v6",
               adjectiveBitmap: 3 << 18, operationalBitmap: 0, lineageID: lineage)
    }

    /// The four ways out of accepted that LOCUSKIT_SPEC § S-3 protects the row
    /// names (contest, supersede, withdraw, decay), each as the store's state
    /// writer drives it.
    private static let exits: [(State, RowVerb)] = [
        (.contested, .contest), (.superseded, .supersede), (.withdrawn, .retract), (.decayed, .decay),
    ]

    private func acceptThenLeave(_ store: DrawerStore, _ id: String, to state: State, via verb: RowVerb) async throws {
        try await store.mutateState(drawerId: id, to: .accepted, via: .promote, changedBy: "test", now: t(1_700_000_100))
        try await store.mutateState(drawerId: id, to: state, via: verb, changedBy: "test", now: t(1_700_000_200))
    }

    /// Overwrite the stored operational bitmap below the store, as a row that
    /// predates bit 31 (cleared) or a synced row (set) would hold it.
    private func setOperational(_ url: URL, _ id: String, _ value: Int64) {
        var db: OpaquePointer?
        let rc: Int32
        do {
            rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        } catch {
            Issue.record(error); return
        }
        guard rc == SQLITE_OK, let db else {
            Issue.record("SQLiteOpen.sqliteOpenV2 open failed"); return
        }
        defer { sqlite3_close(db) }
        let sql = "UPDATE drawers SET operationalBitmap = \(value) WHERE id = '\(id)';"
        #expect(sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK)
    }

    @Test("contest, supersede or withdraw then expunge is refused, and the row stays as it was")
    func leavingAcceptedDoesNotOpenTheErase() async throws {
        for (state, verb) in Self.exits {
            let (store, url) = try await makeStore()
            try await store.addDrawer(drawer(Self.target), now: TestInstant.now)
            try await acceptThenLeave(store, Self.target, to: state, via: verb)
            let before = try #require(try await store.getDrawer(id: Self.target))
            #expect(before.state == state)
            #expect(before.wasEverAccepted, "\(verb): leaving accepted sets bit 31")
            // The mark goes through the gate: the sealed exit event records it.
            let exitEvent = try #require(try await store.auditEventsForRow(UUID(uuidString: Self.target)!).last)
            #expect(exitEvent.afterBitmaps.operational & DrawerFeatureFlags.everAccepted.rawValue != 0,
                    "\(verb): the exit event records bit 31")
            let events = try await store.auditEventCountForRow(UUID(uuidString: Self.target)!)

            do {
                try await store.expungeGated(drawerId: Self.target, changedBy: "test", now: t(1_700_000_300))
                Issue.record("\(verb): an ever-accepted row was expunged")
            } catch let LocusKitError.disciplineViolation(from, to, reason) {
                #expect(from == Int(state.rawValue))
                #expect(to == Int(State.tombstoned.rawValue))
                #expect(reason == DrawerStore.everAcceptedExpungeRefusal)
            }
            let after = try #require(try await store.getDrawer(id: Self.target))
            #expect(after.state == state && after.content == before.content && after.tombstonedAt == nil)
            #expect(try await store.auditEventCountForRow(UUID(uuidString: Self.target)!) == events)
        }
    }

    @Test("a drawer that was never accepted still expunges after a contest")
    func neverAcceptedStillExpunges() async throws {
        let (store, url) = try await makeStore()
        try await store.addDrawer(drawer(Self.target), now: TestInstant.now)
        try await store.mutateState(drawerId: Self.target, to: .contested, via: .contest, changedBy: "test", now: t(1_700_000_100))
        #expect(try await store.getDrawer(id: Self.target)?.wasEverAccepted == false)
        let outcome = try await store.expungeGated(drawerId: Self.target, changedBy: "test", now: t(1_700_000_200))
        #expect(outcome.refusedSiblingIDs.isEmpty)
        #expect(try await store.getDrawer(id: Self.target)?.state == .tombstoned)
    }

    @Test("a row accepted before bit 31 existed is protected by its audit trail alone")
    func auditTrailAloneProtects() async throws {
        let (store, url) = try await makeStore()
        try await store.addDrawer(drawer(Self.target), now: TestInstant.now)
        try await acceptThenLeave(store, Self.target, to: .contested, via: .contest)
        setOperational(url, Self.target, 0)
        #expect(try await store.getDrawer(id: Self.target)?.wasEverAccepted == false, "fixture: the bit is gone")
        await #expect(throws: LocusKitError.disciplineViolation(
            from: Int(State.contested.rawValue), to: Int(State.tombstoned.rawValue),
            reason: DrawerStore.everAcceptedExpungeRefusal)) {
            try await store.expungeGated(drawerId: Self.target, changedBy: "test", now: t(1_700_000_300))
        }
    }

    @Test("a synced row carrying bit 31 with no local accept is protected by the bit alone")
    func bitAloneProtects() async throws {
        let (store, url) = try await makeStore()
        try await store.addDrawer(drawer(Self.target), now: TestInstant.now)
        setOperational(url, Self.target, DrawerFeatureFlags.everAccepted.rawValue)
        await #expect(throws: LocusKitError.disciplineViolation(
            from: Int(State.active.rawValue), to: Int(State.tombstoned.rawValue),
            reason: DrawerStore.everAcceptedExpungeRefusal)) {
            try await store.expungeGated(drawerId: Self.target, changedBy: "test", now: t(1_700_000_300))
        }
    }

    @Test("an ever-accepted lineage sibling is refused and left byte-identical; the head is erased")
    func everAcceptedSiblingIsRefused() async throws {
        for (state, verb) in Self.exits {
            let (store, url) = try await makeStore()
            // The head is filed first: a later capture in the lineage would
            // supersede the target, so the target is filed second (superseding
            // the head) and then accepted and moved out of accepted.
            let lineage = UUID()
            try await store.addDrawer(drawer(Self.head, lineage: lineage, filedAt: 1_699_999_000), now: TestInstant.now)
            try await store.addDrawer(drawer(Self.target, lineage: lineage), now: TestInstant.now)
            try await acceptThenLeave(store, Self.target, to: state, via: verb)
            let before = try #require(try await store.getDrawer(id: Self.target))
            let outcome = try await store.expungeGated(drawerId: Self.head, changedBy: "test", now: t(1_700_000_300))
            #expect(outcome.refusedSiblingIDs == [Self.target], "\(verb)")
            let after = try #require(try await store.getDrawer(id: Self.target))
            #expect(after.adjectiveBitmap == before.adjectiveBitmap && after.operationalBitmap == before.operationalBitmap)
            #expect(after.content == before.content && after.tombstonedAt == nil)
            #expect(try await store.getDrawer(id: Self.head)?.state == .tombstoned)
        }
    }

    @Test("bit 31 is sticky: a gated operational write without it keeps it, and content writes do not clear it")
    func bit31IsSticky() async throws {
        let (store, url) = try await makeStore()
        // The gated operational write is the mutate self-loop, which the gate
        // admits on each Cluster-A state; the fixture uses an active row
        // carrying bit 31 (as a synced row would).
        try await store.addDrawer(drawer(Self.target), now: TestInstant.now)
        setOperational(url, Self.target, DrawerFeatureFlags.everAccepted.rawValue)
        try await store.mutateOperational(drawerId: Self.target, newOperational: DrawerFeatureFlags.hasLinks.rawValue,
                                          changedBy: "test", now: t(1_700_000_400))
        let after = try #require(try await store.getDrawer(id: Self.target))
        #expect(after.wasEverAccepted, "a held bit 31 is written back as 1 by the gated operational write")
        #expect(after.operationalBitmap & DrawerFeatureFlags.hasLinks.rawValue != 0)
        #expect(DrawerFeatureFlags.clearedOnContentWrite & DrawerFeatureFlags.everAccepted.rawValue == 0)
        #expect(DrawerFeatureFlags.captureMask & DrawerFeatureFlags.everAccepted.rawValue == 0)
    }

    @Test("bit 31: wire value, default clear, isolated from the other bits")
    func bit31Accessor() {
        #expect(DrawerFeatureFlags.everAccepted.rawValue == 1 << 31)
        func with(_ operational: Int64) -> Drawer {
            Drawer(id: Self.target, content: "c", parentNodeId: "test-parent", addedBy: "test",
                   filedAt: t(1_700_000_000), embeddingModelID: "minilm-v6",
                   adjectiveBitmap: 0, operationalBitmap: operational)
        }
        #expect(!with(0).wasEverAccepted)
        let both = DrawerFeatureFlags.isVaultClass.rawValue | DrawerFeatureFlags.everAccepted.rawValue
        #expect(with(both).wasEverAccepted && with(both).isVaultClass)
        let cleared = both & ~DrawerFeatureFlags.everAccepted.rawValue
        #expect(!with(cleared).wasEverAccepted && with(cleared).isVaultClass)
        #expect(DrawerFeatureFlags.everAccepted.rawValue & Int64.min == 0)
    }
}
