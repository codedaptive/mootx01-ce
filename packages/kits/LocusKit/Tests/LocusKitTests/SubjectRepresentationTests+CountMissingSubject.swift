// SubjectRepresentationTests+CountMissingSubject.swift: the countMissingSubject debt-counter tests of SubjectRepresentationTests.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension SubjectRepresentationTests {

    // MARK: - countMissingSubject (the debt counter)

    @Test("countMissingSubject counts NULL and version-mismatched rows only")
    func countMissingSubjectSemantics() async throws {
        let (store, url) = try await makeStore()
        let d1 = sampleDrawer(id: "m1")
        let d2 = sampleDrawer(id: "m2")
        let d3 = sampleDrawer(id: "m3")
        let d4 = sampleDrawer(id: "m4")
        let d5 = sampleDrawer(id: "m5")
        for d in [d1, d2, d3, d4, d5] { try await store.addDrawer(d, now: TestInstant.now) }
        let flaggedBits = try #require(try await store.getDrawer(id: d5.id)).operationalBitmap | (Int64(1) << 32)
        _ = try await store.storage.rowStore.update(
            table: "drawers", values: ["operationalBitmap": .bitmap(flaggedBits)],
            where: .eq(Column(table: "drawers", name: "id"), .text(d5.id)))
        _ = try await store.setSubjectRepresentation(
            drawerId: d2.id, subject: "Current-contract subject.",
            pipelineVersion: "minillm-v1", at: t(1_700_000_200))
        _ = try await store.setSubjectRepresentation(
            drawerId: d3.id, subject: "Stale-contract subject.",
            pipelineVersion: "ai-v0-legacy", at: t(1_700_000_200))
        _ = try await store.expungeGated(
            drawerId: d4.id, changedBy: "test", reason: nil,
            now: t(1_700_000_500))

        let missing = try await store.countMissingSubject(pipelineVersion: "minillm-v1")
        #expect(missing == 2)  // d1 (NULL) + d3 (version mismatch)
    }

    // MARK: - countMissingSubject: a NULL version is regeneration debt

    private func subjectDrawer(
        _ id: String, subject: String?, version: String?, tombstonedAt: Date? = nil
    ) -> Drawer {
        Drawer(
            id: TestStorage.tid(id),
            content: "Fixture content for \(id).",
            parentNodeId: "test-parent",
            addedBy: "bilby",
            filedAt: t(1_700_000_000),
            embeddingModelID: "minilm-v6",
            tombstonedAt: tombstonedAt,
            subject: subject,
            subjectPipelineVersion: version
        )
    }

    /// Controls first, then the target, on one store. The controls are rows
    /// the predicate settles already: missing subject and stale version count,
    /// matching version excludes. The empty-content and tombstoned rows each
    /// carry a subject with a NULL version, so each excludes on its own. The
    /// target is live, non-empty, subject set, version NULL: it must count.
    private func assertNullVersionCountsAsDebt(_ store: DrawerStore) async throws {
        let producer = "minillm-v1"
        try await store.addDrawer(subjectDrawer("nv-missing", subject: nil, version: nil), now: TestInstant.now)
        try await store.addDrawer(subjectDrawer("nv-stale", subject: "Stale subject.", version: "ai-v0-legacy"), now: TestInstant.now)
        try await store.addDrawer(subjectDrawer("nv-match", subject: "Current subject.", version: producer), now: TestInstant.now)
        #expect(try await store.countMissingSubject(pipelineVersion: producer) == 2)

        try await store.addDrawer(subjectDrawer("nv-empty", subject: "Empty subject.", version: nil), now: TestInstant.now)
        _ = try await store.storage.rowStore.update(
            table: "drawers",
            values: ["content": .text("")],
            where: .eq(Column(table: "drawers", name: "id"), .text(TestStorage.tid("nv-empty"))))
        try await store.addDrawer(subjectDrawer(
            "nv-tomb", subject: "Tombstoned subject.", version: nil, tombstonedAt: t(1_700_000_300)), now: TestInstant.now)
        #expect(try await store.countMissingSubject(pipelineVersion: producer) == 2,
                "empty content and tombstoned rows exclude")

        let target = subjectDrawer("nv-target", subject: "Meeting moved Thursday.", version: nil)
        try await store.addDrawer(target, now: TestInstant.now)
        let loaded = try #require(try await store.getDrawer(id: target.id))
        #expect(loaded.subject == "Meeting moved Thursday.")
        #expect(loaded.subjectPipelineVersion == nil)
        #expect(try await store.countSubjectDebt() == 1,
                "presence-only debt is unchanged: the target has a subject")
        #expect(try await store.countMissingSubject(pipelineVersion: producer) == 3,
                "a NULL version differs from every producer, so the row is debt")
    }

    @Test("countMissingSubject counts a subject with a NULL version as debt on SQLite")
    func countMissingSubjectNullVersionSQLite() async throws {
        let (store, _) = try await makeStore()
        try await assertNullVersionCountsAsDebt(store)
    }

    @Test("countMissingSubject counts a subject with a NULL version as debt on InMemory")
    func countMissingSubjectNullVersionInMemory() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        try await assertNullVersionCountsAsDebt(store)
    }
}
