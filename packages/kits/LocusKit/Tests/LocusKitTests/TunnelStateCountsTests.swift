// codechi:test zut
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

@Suite struct TunnelStateCountsTests {
    @Test func countsAllTunnelStatesIncludingTombstonesAndUndeclaredLifecycles() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let estate = try await Estate.create(
            storage: storage, owner: OwnerCredentials(ownerIdentifier: "counts-owner"), now: now)
        let store = await estate.store
        let empty = TunnelStateCounts(retired: 0, endorsed: 0, contested: 0, proposed: 0, superseded: 0, withdrawn: 0)
        #expect(try await estate.countTunnelStates() == empty)
        #expect(try await store.countTunnelStates() == empty)

        let child = UUID().uuidString
        let bitmaps: [Int64] = [
            8200, 16392, 16392, 32776, 32784, 32784, 16, 16,
            16, 24, 32, 40, 48, 56, 24, 0,
        ]
        for (index, bitmap) in bitmaps.enumerated() {
            let tunnel = try await estate.capture(TunnelCaptureFrame(
                sourceWing: "Wing", sourceRoom: "Room", targetWing: "Wing", targetRoom: "Room",
                label: "edge-\(index)", addedBy: "test", sourceDrawerId: index == 0 ? child : nil,
                kind: index == 0 ? .parent : .references), now: now)
            let updated = try await storage.rowStore.update(
                table: "tunnels", values: ["operationalBitmap": .bitmap(bitmap)],
                where: .eq(Column(table: "tunnels", name: "id"), .text(tunnel.id)))
            #expect(updated == 1)
        }
        try await store.reparentDrawer(child, newParentId: nil, orderKey: 0,
                                       wing: "Wing", room: "Room", addedBy: "test", now: now)
        let tombstoned = try await storage.rowStore.count(
            table: "tunnels", where: .isNotNull(Column(table: "tunnels", name: "tombstonedAt")))
        #expect(tombstoned == 1)

        let expected = TunnelStateCounts(retired: 1, endorsed: 2, contested: 3, proposed: 4, superseded: 5, withdrawn: 6)
        #expect(try await estate.countTunnelStates() == expected)
        #expect(try await store.countTunnelStates() == expected)
    }
}
