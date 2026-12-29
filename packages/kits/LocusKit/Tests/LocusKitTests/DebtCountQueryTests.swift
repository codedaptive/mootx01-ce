import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

/// Coverage for `countSpanIndexDebt()` and `countSubjectDebt(includingPipelines:)`.
/// Both are a single `SELECT COUNT(*)` through `RowStore.count(table:where:)`, not
/// a materialized batch, because the duty tick polls them every five seconds. Each
/// count must equal the batch on a fixture mixing settled and unsettled rows.
@Suite("Debt count queries — COUNT(*) vs. materialized-row parity (F10)", .scratchDirectory)
struct DebtCountQueryTests {

    private func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    private func makeTempURL() -> URL {
        let name = "locuskit-debt-count-test-\(UUID().uuidString).sqlite"
        return TestScratch.directory
            .appendingPathComponent(name)
    }

    private func makeStore() async throws -> (DrawerStore, URL) {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        return (store, url)
    }

    private func drawer(id: String, content: String) -> Drawer {
        Drawer(
            id: TestStorage.tid(id),
            content: content,
            parentNodeId: "test-parent",
            addedBy: "bilby",
            filedAt: t(1_700_000_000),
            embeddingModelID: "minilm-v6"
        )
    }

    @Test("countSpanIndexDebt matches the materialized span-index-debt batch")
    func spanIndexDebtCountMatchesBatch() async throws {
        let (store, url) = try await makeStore()

        // Five candidate rows; two are already span-indexed (settled), so
        // debt is exactly three — a count naively over ALL rows would be
        // wrong, proving this test actually exercises the predicate.
        for i in 1...5 {
            try await store.addDrawer(drawer(id: "d\(i)", content: "span content \(i)"), now: TestInstant.now)
        }
        _ = try await store.setSpanIndexed(drawerId: TestStorage.tid("d1"), now: TestInstant.now)
        _ = try await store.setSpanIndexed(drawerId: TestStorage.tid("d2"), now: TestInstant.now)

        let count = try await store.countSpanIndexDebt()
        let batch = try await store.spanIndexDebtBatch(limit: 1_000)

        #expect(count == 3, "two of five drawers are already span-indexed")
        #expect(count == batch.count, "COUNT(*) must match the materialized debt batch exactly")
    }

    @Test("countSubjectDebt(includingPipelines:) matches the materialized subject-debt batch")
    func subjectDebtCountMatchesBatch() async throws {
        let (store, url) = try await makeStore()

        // Four rows: d1 has a subject under the current pipeline (settled, not
        // counted); d2 has one under the old pipeline, which `includingPipelines`
        // admits as debt; d3 and d4 have none. Debt is 3, not 4 and not 2.
        for i in 1...4 {
            try await store.addDrawer(drawer(id: "d\(i)", content: "subject content \(i)"), now: TestInstant.now)
        }
        _ = try await store.setSubjectRepresentation(
            drawerId: TestStorage.tid("d1"), subject: "current-pipeline subject",
            pipelineVersion: "minillm-v2", at: t(1_700_000_100),
            changedBy: "subject-rider", reason: nil)
        _ = try await store.setSubjectRepresentation(
            drawerId: TestStorage.tid("d2"), subject: "old-pipeline subject",
            pipelineVersion: "minillm-v1", at: t(1_700_000_100),
            changedBy: "subject-rider", reason: nil)

        let count = try await store.countSubjectDebt(includingPipelines: ["minillm-v1"])
        let batch = try await store.subjectDebtBatch(limit: 1_000, includingPipelines: ["minillm-v1"])

        #expect(count == 3, "d2 (old pipeline) and d3/d4 (no subject) are debt; d1 is settled")
        #expect(count == batch.count, "COUNT(*) must match the materialized debt batch exactly")
    }
}
