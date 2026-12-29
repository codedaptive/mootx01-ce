import Foundation
import Testing
@testable import LocusKit

extension AssociationTests {
    // MARK: - Table isolation

    /// Association writes live in their own table; adding an association
    /// must not affect the drawers or tunnels surfaces, and vice versa.
    @Test("Association ops do not affect drawers or tunnels")
    func tableIsolation() async throws {
        let (store, url) = try await makeStore()

        let tunnel = Tunnel(
            id: "t-1",
            sourceWing: "wing-a", sourceRoom: "room-a",
            targetWing: "wing-b", targetRoom: "room-b",
            label: "references",
            addedBy: "bilby",
            filedAt: t(1_000)
        )
        try await store.addTunnel(tunnel)
        try await store.addAssociation(sampleAssociation(id: "a-iso", sourceWing: "wing-a", sourceRoom: "room-a"))

        // Tunnel surface unaffected by the association write.
        #expect(try await store.getTunnel(id: "t-1") == tunnel)
        #expect(try await store.tunnelsFrom(wing: "wing-a", room: "room-a").count == 1)
        #expect(try await store.associationsFrom(wing: "wing-a", room: "room-a").count == 1)
        // The association did not leak into the tunnel fetch.
        #expect(try await store.getTunnel(id: "a-iso") == nil)
    }

    // MARK: - Persistence across re-open

    /// Closing the store and re-opening the same database file preserves
    /// previously-written associations.
    @Test("idempotent re-open preserves previously-written associations")
    func idempotentReopen() async throws {
        let url = makeTempURL()
        let a = sampleAssociation(id: "a-persist", operationalBitmap: 0x4_3211)
        do {
            let store1 = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
            try await store1.addAssociation(a)
            _ = store1
        }
        let store2 = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        let loaded = try await store2.getAssociation(id: a.id)
        #expect(loaded == a)
    }
}
