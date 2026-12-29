// codechi:test zit
import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

@Suite(.scratchDirectory) struct SubjectDebtCorruptRowsTests {
    @Test(arguments: [0, 1, 2])
    func subjectDebtBatchFlagsUndecodableRows(variant: Int) async throws {
        let (storage, store, corruptIDs, goodIDs) = try await makeCorruptDebtFixture()
        let storageID = TestStorage.tid("storage-corrupt")
        let early = Date(timeIntervalSince1970: 1_699_999_999)
        try await store.addDrawer(Drawer(
            id: storageID, content: "storage debt", parentNodeId: "test-parent", addedBy: "test",
            filedAt: early, eventTime: early, embeddingModelID: "test-v1"), now: TestInstant.now)
        let idColumn = Column(table: "drawers", name: "id")
        let full = try await storage.rowStore.query(table: "drawers", where: .eq(idColumn, .text(storageID)),
                                                    orderBy: [], limit: nil, offset: nil)
        let columns = try #require(full.first).values.keys.filter { $0 != "filedAt" }.sorted()
        _ = try await storage.rowStore.update(table: "drawers", values: ["filedAt": .text("invalid-date")],
                                               where: .eq(idColumn, .text(storageID)))
        var before: [String: [String: TypedValue]] = [:]
        for id in corruptIDs + [storageID] {
            let selected = id == storageID ? columns : nil
            let rows = try await storage.rowStore.query(table: "drawers", where: .eq(idColumn, .text(id)),
                                                        orderBy: [], limit: nil, offset: nil, columns: selected)
            before[id] = try #require(rows.first).values
        }
        let pipelines = variant == 0 ? [] : ["minillm-v1"]
        let producer = variant == 2 ? "minillm-v2" : nil
        #expect(try await store.countSubjectDebt(includingPipelines: pipelines, refusedBy: producer) == 44)
        let batch = try await store.subjectDebtBatch(limit: 2, includingPipelines: pipelines, refusedBy: producer)
        #expect(batch.map(\.id) == Array(goodIDs.prefix(2)))
        #expect(try await store.countSubjectDebt(includingPipelines: pipelines, refusedBy: producer) == 3)
        let later = try await store.subjectDebtBatch(limit: 32, includingPipelines: pipelines, refusedBy: producer)
        #expect(later.map(\.id) == goodIDs)
        for id in corruptIDs + [storageID] {
            let selected = id == storageID ? columns : nil
            let rows = try await storage.rowStore.query(table: "drawers", where: .eq(idColumn, .text(id)),
                                                        orderBy: [], limit: nil, offset: nil, columns: selected)
            var expected = try #require(before[id])
            guard case .bitmap(let bits)? = expected["operationalBitmap"] else {
                Issue.record("missing operational bitmap")
                continue
            }
            expected["operationalBitmap"] = .bitmap(bits | (Int64(1) << 32))
            #expect(try #require(rows.first).values == expected)
        }
        do {
            _ = try await storage.rowStore.query(table: "drawers", where: .eq(idColumn, .text(storageID)),
                                                  orderBy: [], limit: nil, offset: nil)
            Issue.record("storage-corrupt date was changed")
        } catch let error as StorageError {
            #expect(error == .corruptStoredValue(table: "drawers", column: "filedAt", storedText: "invalid-date"))
        }
    }
}
