import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerStoreTests {
    // MARK: - Tunnel CRUD

    private func sampleTunnel(
        id: String = "t1",
        sourceWing: String = "wing-a",
        sourceRoom: String = "room-a",
        targetWing: String = "wing-b",
        targetRoom: String = "room-b",
        filedAt: Date? = nil
    ) -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: sourceWing, sourceRoom: sourceRoom,
            targetWing: targetWing, targetRoom: targetRoom,
            label: "links",
            addedBy: "bilby",
            filedAt: filedAt ?? t(1_700_000_000)
        )
    }

    @Test("addTunnel + getTunnel round-trip")
    func addGetTunnel() async throws {
        let (store, url) = try await makeStore()
        let original = sampleTunnel()
        try await store.addTunnel(original)
        let loaded = try await store.getTunnel(id: original.id)
        #expect(loaded == original)
    }

    @Test("getTunnel returns nil for unknown id")
    func getTunnelMiss() async throws {
        let (store, url) = try await makeStore()
        #expect(try await store.getTunnel(id: "nope") == nil)
    }

    @Test("tunnelsFrom(wing:) returns only tunnels rooted in that wing")
    func tunnelsFromWing() async throws {
        let (store, url) = try await makeStore()
        try await store.addTunnel(sampleTunnel(id: "a", sourceWing: "w1"))
        try await store.addTunnel(sampleTunnel(id: "b", sourceWing: "w1"))
        try await store.addTunnel(sampleTunnel(id: "c", sourceWing: "w2"))
        let result = try await store.tunnelsFrom(wing: "w1")
        #expect(Set(result.map(\.id)) == ["a", "b"])
    }

    @Test("tunnelsFrom(wing:room:) restricts to a wing/room pair")
    func tunnelsFromWingRoom() async throws {
        let (store, url) = try await makeStore()
        try await store.addTunnel(sampleTunnel(id: "a", sourceWing: "w", sourceRoom: "r1"))
        try await store.addTunnel(sampleTunnel(id: "b", sourceWing: "w", sourceRoom: "r2"))
        let result = try await store.tunnelsFrom(wing: "w", room: "r1")
        #expect(result.map(\.id) == ["a"])
    }

    @Test("tunnelsTo(wing:) returns only tunnels whose target is that wing")
    func tunnelsToWing() async throws {
        let (store, url) = try await makeStore()
        try await store.addTunnel(sampleTunnel(id: "a", targetWing: "w1"))
        try await store.addTunnel(sampleTunnel(id: "b", targetWing: "w2"))
        let result = try await store.tunnelsTo(wing: "w1")
        #expect(result.map(\.id) == ["a"])
    }

    @Test("addTunnel rejects empty label with invalidContent")
    func emptyTunnelLabelRejected() async throws {
        let (store, url) = try await makeStore()
        let t1 = Tunnel(id: "t", sourceWing: "w", sourceRoom: "r",
                        targetWing: "w2", targetRoom: "r2",
                        label: "", addedBy: "b", filedAt: t(1))
        do {
            try await store.addTunnel(t1)
            Issue.record("expected invalidContent for empty label")
        } catch let LocusKitError.invalidContent(message) {
            #expect(message == "label must not be empty")
        }
    }
}
