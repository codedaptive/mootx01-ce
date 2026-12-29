// TunnelReadOrderTests.swift
//
// Tunnel reads order by filing time, then by tunnel id, in both ports
// (LOCUSKIT_SPEC § ID binding, tunnel read order). A lens walks the tunnels in
// this order, so ties at one filing time must break the same way in both ports.

import Foundation
import Testing
@testable import LocusKit

@Suite("Tunnel read order", .scratchDirectory)
struct TunnelReadOrderTests {

    @Test func tunnelsFiledAtOneTimeReadInIdOrder() async throws {
        let url = TestStorage.tempURL()
        defer {
            for suffix in ["", "-wal", "-shm"] { try? FileManager.default.removeItem(atPath: url.path + suffix) }
        }
        let storage = TestStorage.sqlite(url)
        try await storage.open(schema: LocusKitSchema.schema)
        let at = Date(timeIntervalSince1970: 1_700_000_000)
        let store = try await DrawerStore(storage: storage, now: at)
        // Filed in an order that is not id order: C, A, B; then one later.
        for (id, filedAt) in [("C", at), ("A", at), ("B", at), ("0-later", at.addingTimeInterval(1))] {
            try await store.addTunnel(Tunnel(
                id: id, sourceWing: "w", sourceRoom: "r", sourceDrawerId: "s-\(id)",
                targetWing: "w", targetRoom: "r", targetDrawerId: "t-\(id)",
                label: "relates", addedBy: "test", filedAt: filedAt))
        }
        #expect(try await store.tunnelsFrom(wing: "w").map(\.id) == ["A", "B", "C", "0-later"])
        #expect(try await store.tunnelsFrom(wing: "w", room: "r").map(\.id) == ["A", "B", "C", "0-later"])
    }
}
