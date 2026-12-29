// codechi:test zit
import PersistenceKit
import Testing
@testable import LocusKit

extension SubjectDebtCorruptRowsTests {
    @Test func contentWriteClearsNotSubjectAndRestoresDebt() async throws {
        let (storage, store, _, goodIDs) = try await makeCorruptDebtFixture()
        _ = try await store.subjectDebtBatch(limit: 32)
        let id = goodIDs[0]
        _ = try await store.setSubjectRepresentation(
            drawerId: id, subject: "settled", pipelineVersion: "minillm-v2", at: TestInstant.now,
            changedBy: "test", reason: nil)
        let predicate = StoragePredicate.eq(Column(table: "drawers", name: "id"), .text(id))
        let rows = try await storage.rowStore.query(table: "drawers", where: predicate,
                                                    orderBy: [], limit: nil, offset: nil)
        guard case .bitmap(let bits)? = try #require(rows.first)["operationalBitmap"] else {
            Issue.record("missing operational bitmap")
            return
        }
        _ = try await storage.rowStore.update(table: "drawers",
            values: ["operationalBitmap": .bitmap(bits | (Int64(1) << 32))], where: predicate)
        #expect(try await store.countSubjectDebt() == 2)
        #expect(try await store.updateDatasetContent(drawerId: id, content: "changed", now: TestInstant.now) == 1)
        let after = try await storage.rowStore.query(table: "drawers", where: predicate,
                                                     orderBy: [], limit: nil, offset: nil)
        guard case .bitmap(let result)? = try #require(after.first)["operationalBitmap"] else {
            Issue.record("missing operational bitmap")
            return
        }
        #expect(result & (Int64(1) << 32) == 0)
        #expect(after.first?["content"] == .text("changed"))
        #expect(after.first?["subject"] == .null)
        #expect(try await store.countSubjectDebt() == 3)
        #expect(try await store.subjectDebtBatch(limit: 32).map(\.id) == goodIDs)
    }
}
