@testable import LocusKitSchemaMigrations
import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

extension KGFactIdentityBackfillTests {
    @Test("a value matching two rules stays put and is counted")
    func multiMatchStaysPut() async throws {
        let url = makeTempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)

        try await store.addDrawer(Drawer(
            id: TestStorage.tid("imported-drawer"), content: "imported",
            parentNodeId: "test-parent", addedBy: "bilby", filedAt: t(1_000),
            embeddingModelID: "test-v1", lineageID: Self.palaceLineage), now: TestInstant.now)
        try await store.addKGFact(KGFact(
            id: "f-ambiguous", subject: "s", predicate: "p", object: "o",
            sourceDrawerID: "t_ambiguous_0001", filedAt: t(1_700_000_000)))
        try await store.addKGFact(KGFact(
            id: "f-ambiguous-temporal", subject: "t_ambiguous_0001",
            predicate: "temporal:valid_to", object: "2021-01-01",
            sourceDrawerID: "", filedAt: t(1_700_000_000)))

        let ambiguousResolver: @Sendable (String) -> UUID = { key in
            key == "t_ambiguous_0001" ? Self.palaceLineage : Self.nullResolver(key)
        }
        let report = try await KGFactIdentityBackfill.run(
            rows: storage.rowStore, resolveForeignKey: MigrationResolver(resolve: ambiguousResolver))

        #expect(report.scanned == 1)
        #expect(report.unclassified == 1)
        let f = try #require(try await store.getKGFact(id: "f-ambiguous"))
        #expect(f.sourceDrawerID == "t_ambiguous_0001",
            "a multi-match value must never be moved on a guess")
        await storage.close()
    }

    @Test("nonzero fact bitmaps are never clobbered by inheritance")
    func nonzeroBitmapsAreNeverClobbered() async throws {
        let url = makeTempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)

        let anchorID = TestStorage.tid("anchor-drawer")
        try await store.addDrawer(Drawer(
            id: anchorID, content: "anchor", parentNodeId: "test-parent",
            addedBy: "bilby", filedAt: t(1_000), embeddingModelID: "test-v1",
            provenance: 7,
            adjectiveBitmap: Int64(AdjectiveSensitivity.restricted.rawValue) << 6), now: TestInstant.now)
        try await store.addKGFact(KGFact(
            id: "f-retired", subject: "s", predicate: "p", object: "o",
            sourceDrawerID: anchorID, adjectiveBitmap: 18,
            filedAt: t(1_700_000_000)))

        let report = try await KGFactIdentityBackfill.run(
            rows: storage.rowStore, resolveForeignKey: MigrationResolver(resolve: Self.nullResolver))

        #expect(report.localDrawerIDs == 1)
        #expect(report.inheritanceApplied == 0)
        let f = try #require(try await store.getKGFact(id: "f-retired"))
        #expect(f.adjectiveBitmap == 18)
        #expect(f.provenanceBitmap == 0)
        await storage.close()
    }

    @Test("retired facts are still migrated — the scan includes them")
    func retiredFactsAreMigrated() async throws {
        let url = makeTempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)

        try await store.addKGFact(KGFact(
            id: "f-retired-host", subject: "s", predicate: "p", object: "o",
            sourceDrawerID: "mootx01", filedAt: t(1_700_000_000)))
        try await store.withdrawKGFact(id: "f-retired-host", changedBy: "test-actor", reason: nil, now: Date(timeIntervalSince1970: 1_700_000_000))

        let report = try await KGFactIdentityBackfill.run(
            rows: storage.rowStore, resolveForeignKey: MigrationResolver(resolve: Self.nullResolver))

        #expect(report.hostIdentities == 1)
        let f = try #require(try await store.getKGFact(id: "f-retired-host"))
        #expect(f.addedBy == "mootx01")
        #expect(f.sourceDrawerID.isEmpty)
        #expect(f.adjectiveBitmap & 0x3F == 18)
        await storage.close()
    }
}
