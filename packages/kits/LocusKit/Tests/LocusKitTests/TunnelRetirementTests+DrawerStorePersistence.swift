// TunnelRetirementTests+DrawerStorePersistence.swift: the DrawerStore retire/unretire persistence tests of TunnelRetirementTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension TunnelRetirementTests {

    // MARK: - DrawerStore persistence tests

    @Test("retireTunnel persists bit 13 to SQLite")
    func retireTunnelPersistsBit() async throws {
        let estate = try await makeEstate()
        let tunnel = dreamedTunnel(id: "t-dreamed-1")
        try await estate.store.addTunnel(tunnel)

        let now = Date()
        try await estate.store.retireTunnel(id: "t-dreamed-1", changedBy: "bilby", now: now)

        let fetched = try await estate.store.getTunnel(id: "t-dreamed-1")
        #expect(fetched?.isRetired == true, "retirement bit must survive round-trip through SQLite")
    }

    @Test("activeTunnelsFrom(drawerIds:) groups the named sources' active tunnels in filedAt order")
    func batchedActiveTunnelsFromGroupsBySource() async throws {
        let estate = try await makeEstate()
        func tunnel(_ id: String, from source: String, to target: String, at offset: TimeInterval) -> Tunnel {
            Tunnel(
                id: id,
                sourceWing: "src", sourceRoom: "r1", sourceDrawerId: source,
                targetWing: "tgt", targetRoom: "r2", targetDrawerId: target,
                label: "edge-\(id)", kind: .references,
                addedBy: "bilby", filedAt: Date(timeIntervalSinceReferenceDate: offset),
                orderKey: nil
            )
        }
        try await estate.store.addTunnel(tunnel("ta-2", from: "d-a", to: "x-2", at: 10))
        try await estate.store.addTunnel(tunnel("ta-1", from: "d-a", to: "x-1", at: 0))
        try await estate.store.addTunnel(tunnel("tb-1", from: "d-b", to: "x-3", at: 0))
        try await estate.store.addTunnel(tunnel("ta-retired", from: "d-a", to: "x-4", at: 5).withDreamedProvenance())
        try await estate.store.retireTunnel(id: "ta-retired", changedBy: "bilby", now: Date())

        let grouped = try await estate.activeTunnelsFrom(drawerIds: ["d-a", "d-missing"])
        #expect(grouped.keys.sorted() == ["d-a"], "only sources with active tunnels appear")
        #expect(grouped["d-a"]?.map(\.id) == ["ta-1", "ta-2"], "filedAt ascending, the retired tunnel excluded")
        let single = try await estate.activeTunnelsFrom(drawerId: "d-a")
        #expect(single.map(\.id) == grouped["d-a"]?.map(\.id), "the batched read agrees with the single-source read")
        let empty = try await estate.activeTunnelsFrom(drawerIds: [])
        #expect(empty.isEmpty)
    }

    @Test("unretireTunnel clears bit 13 in SQLite")
    func unretireTunnelClearsBit() async throws {
        let estate = try await makeEstate()
        let tunnel = dreamedTunnel(id: "t-dreamed-2")
        try await estate.store.addTunnel(tunnel)

        let now = Date()
        try await estate.store.retireTunnel(id: "t-dreamed-2", changedBy: "bilby", now: now)
        try await estate.store.unretireTunnel(id: "t-dreamed-2", changedBy: "bilby", now: now)

        let fetched = try await estate.store.getTunnel(id: "t-dreamed-2")
        #expect(fetched?.isRetired == false, "un-retirement must clear bit 13 in SQLite")
    }

    @Test("retireTunnel throws tunnelNotFound for unknown id")
    func retireTunnelThrowsForUnknownId() async throws {
        let estate = try await makeEstate()
        let now = Date()
        await #expect(throws: LocusKitError.tunnelNotFound(id: "no-such-tunnel")) {
            try await estate.store.retireTunnel(id: "no-such-tunnel", changedBy: "bilby", now: now)
        }
    }

    @Test("unretireTunnel throws tunnelNotFound for unknown id")
    func unretireTunnelThrowsForUnknownId() async throws {
        let estate = try await makeEstate()
        let now = Date()
        await #expect(throws: LocusKitError.tunnelNotFound(id: "no-such-tunnel")) {
            try await estate.store.unretireTunnel(id: "no-such-tunnel", changedBy: "bilby", now: now)
        }
    }
}
