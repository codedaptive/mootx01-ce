// ContainerFingerprintStoreTests+Aggregate.swift

import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

extension ContainerFingerprintStoreTests {
    // MARK: - Incremental OR-in

    @Test("orIn maintains the room row and the wing roll-up")
    func orInMaintainsRoomAndWing() async throws {
        let (store, url) = try await makeStore()
        try await store.orIn(wing: "w", room: "r1", adjective: 0b0001, operational: 0b0010, provenance: 0b0100,
                             now: TestInstant.now)
        try await store.orIn(wing: "w", room: "r2", adjective: 0b1000, operational: 0b0000, provenance: 0b0000,
                             now: TestInstant.now)

        let r1 = try await store.get(wing: "w", room: "r1")
        // operationalAnd for r1 = -1 (identity) & 0b0010 = 0b0010.
        #expect(r1 == ContainerFingerprint(adjective: 0b0001, operational: 0b0010, provenance: 0b0100,
                                           operationalAnd: 0b0010))
        let wing = try await store.get(wing: "w", room: "")
        // Wing AND = r1.operationalAnd & r2.operationalAnd = 0b0010 & 0b0000 = 0.
        #expect(wing == ContainerFingerprint(adjective: 0b1001, operational: 0b0010, provenance: 0b0100,
                                             operationalAnd: 0b0000))
    }

    @Test("orIn into the same room accumulates by OR")
    func orInAccumulates() async throws {
        let (store, url) = try await makeStore()
        try await store.orIn(wing: "w", room: "r", adjective: 0b0001, operational: 0, provenance: 0, now: TestInstant.now)
        try await store.orIn(wing: "w", room: "r", adjective: 0b0010, operational: 0, provenance: 0, now: TestInstant.now)
        let r = try await store.get(wing: "w", room: "r")
        #expect(r?.adjective == 0b0011)
    }

    @Test("An unmaterialized container reads back as nil, meaning scan")
    func absentIsNil() async throws {
        let (store, url) = try await makeStore()
        #expect(try await store.get(wing: "w", room: "none") == nil)
    }

    // MARK: - Rebuild

    @Test("rebuildRoom tightens an over-set row to the OR of its active drawers")
    func rebuildTightens() async throws {
        let (store, url) = try await makeStore()
        // Simulate a stale over-approximation, then rebuild from a
        // smaller active set.
        try await store.orIn(wing: "w", room: "r", adjective: 0b1111, operational: 0, provenance: 0, now: TestInstant.now)
        let active = [drawer(id: "1", adj: 0b0001 << 26, op: 0, prov: 0),
                      drawer(id: "2", adj: 0b0010 << 26, op: 0, prov: 0)]
        try await store.rebuildRoom(wing: "w", room: "r", activeDrawers: active, now: TestInstant.now)
        let r = try await store.get(wing: "w", room: "r")
        #expect(r?.adjective == 0b0011 << 26)
    }

    @Test("rebuildAll covers every container and rolls up the wing")
    func rebuildAllCoversContainers() async throws {
        let (store, url) = try await makeStore()
        let ds = [drawer(id: "1", adj: 0b001 << 26, op: 0, prov: 0, parentNodeId: "room-r1-node"),
                  drawer(id: "2", adj: 0b010 << 26, op: 0, prov: 0, parentNodeId: "room-r1-node"),
                  drawer(id: "3", adj: 0b100 << 26, op: 0, prov: 0, parentNodeId: "room-r2-node")]
        // rebuildAll requires nodeNames to resolve parentNodeId to wing/room.
        let nodeNames: [String: (wing: String, room: String)] = [
            "room-r1-node": (wing: "w", room: "r1"),
            "room-r2-node": (wing: "w", room: "r2")
        ]
        try await store.rebuildAll(activeDrawers: ds, nodeNames: nodeNames, now: TestInstant.now)
        #expect(try await store.get(wing: "w", room: "r1")?.adjective == 0b011 << 26)
        #expect(try await store.get(wing: "w", room: "r2")?.adjective == 0b100 << 26)
        #expect(try await store.get(wing: "w", room: "")?.adjective == 0b111 << 26)
    }
}
