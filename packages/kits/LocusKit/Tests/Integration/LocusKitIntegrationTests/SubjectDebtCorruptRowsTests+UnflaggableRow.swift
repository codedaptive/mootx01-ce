// codechi:test zit
import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension SubjectDebtCorruptRowsTests {
    @Test func subjectDebtBatchFillsLimitPastUnflaggableRow() async throws {
        let (storage, store, _, goodIDs) = try await makeCorruptDebtFixture()
        let stuckID = TestStorage.tid("unflaggable")
        let early = Date(timeIntervalSince1970: 1_699_999_999)
        try await store.addDrawer(Drawer(
            id: stuckID, content: "stuck debt", parentNodeId: "test-parent", addedBy: "test",
            filedAt: early, eventTime: early, embeddingModelID: "test-v1"), now: TestInstant.now)
        let blobID = TypedValue.blob(Data([0]))
        _ = try await storage.rowStore.update(
            table: "drawers", values: ["id": blobID, "lineageID": .text("")],
            where: .eq(Column(table: "drawers", name: "id"), .text(stuckID)))
        let stuck = StoragePredicate.eq(Column(table: "drawers", name: "id"), blobID)
        let before = try await storage.rowStore.query(table: "drawers", where: stuck,
                                                      orderBy: [], limit: nil, offset: nil)
        #expect(before.count == 1)

        for limit in 1...3 {
            let batch = try await store.subjectDebtBatch(limit: limit)
            #expect(batch.map(\.id) == Array(goodIDs.prefix(limit)), "limit \(limit)")
        }
        let after = try await storage.rowStore.query(table: "drawers", where: stuck,
                                                     orderBy: [], limit: nil, offset: nil)
        #expect(after.map(\.values) == before.map(\.values))
        let count = try await store.countSubjectDebt()
        #expect(count == 4)
    }
}
