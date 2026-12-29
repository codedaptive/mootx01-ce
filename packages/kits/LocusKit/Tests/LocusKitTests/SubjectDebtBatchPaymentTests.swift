// codechi:test zut
import Foundation
import os
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite struct SubjectDebtBatchPaymentTests {
    @Test func batchDoesNotSkipAfterPaymentBetweenPages() async throws {
        let memory = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let ids = ["C1", "G1", "G2", "G3", "G4", "G5"].map { TestStorage.tid($0) }
        let pending = OSAllocatedUnfairLock<(id: String?, pagesRead: Int)>(initialState: (ids[1], 0))
        let storage = HookedStorage(inner: memory, hook: { base, query in
            if query.table == "drawers", query.columns == nil {
                let paid = pending.withLock { state -> String? in
                    state.pagesRead += 1
                    return state.pagesRead == 2 ? state.id : nil
                }
                if let paid {
                    _ = try await base.update(table: "drawers", values: ["subject": .text("paid")],
                                              where: .eq(Column(table: "drawers", name: "id"), .text(paid)))
                }
            }
            return try await query.run(on: base)
        })
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        let start = Date(timeIntervalSince1970: 1_700_000_000)
        for (index, id) in ids.enumerated() {
            try await store.addDrawer(Drawer(
                id: id, content: "subject debt", parentNodeId: "test-parent", addedBy: "test",
                filedAt: start, eventTime: start.addingTimeInterval(TimeInterval(index)), embeddingModelID: "test-v1"),
                now: TestInstant.now)
        }
        _ = try await memory.rowStore.update(
            table: "drawers", values: ["lineageID": .text("not-a-uuid")],
            where: .eq(Column(table: "drawers", name: "id"), .text(ids[0])))

        let batch = try await store.subjectDebtBatch(limit: 4)
        #expect(batch.map(\.id) == [ids[2], ids[3], ids[4], ids[5]])
    }
}
