import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

@Suite("RowStore grouped count forwarding", .scratchDirectory)
struct RowStoreCountGroupedForwardingTests {
    @Test(arguments: ["sensitivity", "inbound", "sourceMutation"])
    func countGroupedForwards(wrapper: String) async throws {
        let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let store = try await DrawerStore(storage: base, now: now)
        #expect(await store.installSourceMutationObserver(backing: base, observer: S241ClockObserver()))
        for (id, content, parent, bits) in [
            ("1", "Alpha", "selected", Int64(0)), ("2", "ALPHA", "selected", 0),
            ("3", "alpha", "selected", 32 << 6), ("4", "Beta", "selected", 0),
            ("5", "Beta", "excluded", 0),
        ] {
            _ = try await base.rowStore.insert(table: "drawers", values: [
                "id": .text(id), "content": .text(content), "parent_node_id": .text(parent),
                "addedBy": .text("test"), "filedAt": .timestamp(now), "eventTime": .timestamp(now),
                "embeddingModelID": .text("test"), "provenance": .bitmap(0),
                "adjectiveBitmap": .bitmap(bits), "operationalBitmap": .bitmap(0),
                "lineageID": .text(""), "udcCode": .text("")
            ])
        }
        let predicate = StoragePredicate.eq(Column(table: "drawers", name: "parent_node_id"), .text("selected"))
        let expected = [RowGroupCount(key: "alpha", count: 3), RowGroupCount(key: "beta", count: 1)]
        if wrapper == "sourceMutation" {
            try await store.sourceTransaction(isolation: .serializable, now: now) { tx in
                #expect((try? await tx.rowStore.countGrouped(table: "drawers", groupBy: .asciiLowercased("content"), where: predicate)) == expected)
            }
        } else {
            let storage: any Storage = wrapper == "inbound"
                ? InboundSyncStorage(wrapping: base, now: { now })
                : SensitivityFilteredStorage(wrapping: base, now: { now })
            #expect((try? await storage.rowStore.countGrouped(table: "drawers", groupBy: .asciiLowercased("content"), where: predicate)) == expected)
        }
    }
}
