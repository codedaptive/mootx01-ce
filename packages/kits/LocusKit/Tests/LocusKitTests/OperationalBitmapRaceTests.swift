import Foundation
import Testing
import PersistenceKit
@testable import LocusKit

/// The consolidation writers read a constituent's `operationalBitmap` inside
/// the transaction that writes bit 21 back (LOCUSKIT_SPEC § operationalBitmap
/// bit 31, Every writer reads inside its transaction), so a bit a peer
/// set before that transaction opened survives: above all bit 31
/// `everAccepted`, which protects the drawer from expunge (S-3). The race is
/// staged with `RacingStorage`: a peer's write that commits as the writer's
/// transaction opens, after any read made before it.
@Suite("A synced bit 31 survives the operationalBitmap writers", .scratchDirectory)
struct OperationalBitmapRaceTests {

    private func t(_ epoch: TimeInterval) -> Date { Date(timeIntervalSince1970: epoch) }

    private func episodic(_ id: String) -> Drawer {
        Drawer(id: TestStorage.tid(id), content: "episodic content \(id)", parentNodeId: "test-parent",
               addedBy: "newton", filedAt: t(1_700_000_000), embeddingModelID: "test-model-v1")
    }

    private func vague(_ id: String, lineage: UUID = UUID()) -> Drawer {
        Drawer(id: TestStorage.tid(id), content: "vague summary \(id)", parentNodeId: "test-parent",
               addedBy: "newton", filedAt: t(1_700_001_000), embeddingModelID: "test-model-v1",
               operationalBitmap: DrawerFeatureFlags.isVague.rawValue, lineageID: lineage)
    }

    private func operational(_ base: any Storage, _ id: String) async throws -> Int64 {
        let row = try #require(try await base.rowStore.query(
            table: "drawers", where: .eq(Column(table: "drawers", name: "id"), .text(id)),
            orderBy: [], limit: 1, offset: nil).first)
        switch row["operationalBitmap"] {
        case .bitmap(let bits)?, .int(let bits)?: return bits
        default: Issue.record("stored \(String(describing: row["operationalBitmap"]))"); return 0
        }
    }

    /// Stage a peer's write that sets bit 31 on `id` the next time a
    /// transaction opens.
    private func stagePeerMark(_ racing: RacingStorage, _ base: any Storage, _ id: String) async throws {
        let seen = try await operational(base, id)
        #expect(seen & DrawerFeatureFlags.everAccepted.rawValue == 0, "fixture: no mark before the race")
        racing.stage(id: id, values: ["operationalBitmap": .bitmap(seen | DrawerFeatureFlags.everAccepted.rawValue)])
    }

    private func expectMarkSurvives(_ racing: RacingStorage, _ base: any Storage, _ id: String,
                                    _ writer: String) async throws {
        #expect(racing.applied, "\(writer): the race was applied")
        let after = try await operational(base, id)
        #expect(after & DrawerFeatureFlags.everAccepted.rawValue != 0, "\(writer): the peer's bit 31 survives")
        #expect(after & DrawerFeatureFlags.representedByVague.rawValue != 0, "\(writer): bit 21 is written")
    }

    @Test("consolidateTransactionally keeps a bit 31 a peer set as its transaction opened")
    func consolidateKeepsThePeerMark() async throws {
        let url = TestStorage.tempURL()
        let base = TestStorage.sqlite(url)
        let racing = RacingStorage(base: base)
        let store = try await DrawerStore(storage: racing, now: TestInstant.now)
        let constituents = ["c1", "c2", "c3"].map(episodic)
        for drawer in constituents { try await store.addDrawer(drawer, now: TestInstant.now) }
        try await stagePeerMark(racing, base, constituents[1].id)
        try await store.consolidateTransactionally(vagueDrawer: vague("v1"), constituentIDs: constituents.map(\.id),
                                                   addedBy: "newton", now: t(1_700_002_000))
        try await expectMarkSurvives(racing, base, constituents[1].id, "consolidate")
    }

    @Test("foldInTransactionally keeps a bit 31 a peer set as its transaction opened")
    func foldInTransactionallyKeepsThePeerMark() async throws {
        let url = TestStorage.tempURL()
        let base = TestStorage.sqlite(url)
        let racing = RacingStorage(base: base)
        let store = try await DrawerStore(storage: racing, now: TestInstant.now)
        let constituents = ["c1", "c2", "c3", "c4"].map(episodic)
        for drawer in constituents { try await store.addDrawer(drawer, now: TestInstant.now) }
        let v1 = vague("v1")
        try await store.consolidateTransactionally(vagueDrawer: v1, constituentIDs: constituents.prefix(3).map(\.id),
                                                   addedBy: "newton", now: t(1_700_002_000))
        try await stagePeerMark(racing, base, constituents[3].id)
        try await store.foldInTransactionally(vagueV2: vague("v2", lineage: v1.lineageID), priorVagueID: v1.id,
                                              enlargedConstituentIDs: constituents.map(\.id),
                                              addedBy: "newton", now: t(1_700_003_000))
        try await expectMarkSurvives(racing, base, constituents[3].id, "foldInTransactionally")
    }

    @Test("foldInTransactionally keeps a bit 31 on an existing constituent as its transaction opens")
    func foldInTransactionallyKeepsExistingConstituentPeerMark() async throws {
        let url = TestStorage.tempURL()
        let base = TestStorage.sqlite(url)
        let racing = RacingStorage(base: base)
        let store = try await DrawerStore(storage: racing, now: TestInstant.now)
        let constituents = ["c1", "c2", "c3", "c4"].map(episodic)
        for drawer in constituents { try await store.addDrawer(drawer, now: TestInstant.now) }
        let v1 = vague("v1")
        try await store.consolidateTransactionally(vagueDrawer: v1, constituentIDs: constituents.prefix(3).map(\.id),
                                                   addedBy: "newton", now: t(1_700_002_000))
        try await stagePeerMark(racing, base, constituents[1].id)
        try await store.foldInTransactionally(vagueV2: vague("v2", lineage: v1.lineageID), priorVagueID: v1.id,
                                              enlargedConstituentIDs: constituents.map(\.id),
                                              addedBy: "newton", now: t(1_700_003_000))
        try await expectMarkSurvives(racing, base, constituents[1].id, "foldInTransactionally")
    }
}
