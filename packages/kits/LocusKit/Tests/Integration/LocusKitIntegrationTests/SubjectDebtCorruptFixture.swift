// codechi:test zit
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

func makeCorruptDebtFixture() async throws -> (SQLiteStorage, DrawerStore, [String], [String]) {
    let storage = TestStorage.sqlite(TestStorage.tempURL())
    let store = try await DrawerStore(storage: storage, now: TestInstant.now)
    let corruptIDs = (0..<40).map { TestStorage.tid("corrupt-\($0)") }
    let goodIDs = [TestStorage.tid("good-1"), TestStorage.tid("good-2"), TestStorage.tid("good-3")]
    let early = Date(timeIntervalSince1970: 1_700_000_000)
    let late = Date(timeIntervalSince1970: 1_700_000_100)
    for (index, id) in corruptIDs.enumerated() {
        let drawer = Drawer(
            id: id, content: "subject debt", parentNodeId: "test-parent", addedBy: "test",
            filedAt: early, eventTime: early.addingTimeInterval(TimeInterval(index)), embeddingModelID: "test-v1")
        try await store.addDrawer(drawer, now: TestInstant.now)
        let changed = try await storage.rowStore.update(
            table: "drawers", values: ["lineageID": .text("not-a-uuid")],
            where: .eq(Column(table: "drawers", name: "id"), .text(id)))
        #expect(changed == 1)
    }
    for (index, id) in goodIDs.enumerated() {
        let drawer = Drawer(
            id: id, content: "subject debt", parentNodeId: "test-parent", addedBy: "test",
            filedAt: early, eventTime: late.addingTimeInterval(TimeInterval(index)), embeddingModelID: "test-v1")
        try await store.addDrawer(drawer, now: TestInstant.now)
    }
    return (storage, store, corruptIDs, goodIDs)
}
