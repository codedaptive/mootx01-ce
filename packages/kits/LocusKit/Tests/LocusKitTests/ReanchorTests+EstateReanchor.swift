// ReanchorTests+EstateReanchor.swift: the Estate.reanchor verb-wrapper tests of ReanchorTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension ReanchorTests {

    // MARK: - Estate.reanchor — verb wrapper

    @Test("Estate.reanchor: both toRoom and toLattice nil throws invalidContent")
    func estateReanchorEmptyThrows() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)
        await #expect(throws: LocusKitError.self) {
            try await estate.reanchor(rowID: drawer.id, toRoom: nil, toLattice: nil, now: TestInstant.now)
        }
    }

    @Test("Estate.reanchor: non-existent rowID throws drawerNotFound")
    func estateReanchorNotFound() async throws {
        let (estate, _) = try await makeEstate()
        await #expect(throws: LocusKitError.self) {
            try await estate.reanchor(rowID: Self.idAbsent, toRoom: "new-room", now: TestInstant.now)
        }
    }

    @Test("Estate.reanchor: toRoom call succeeds without error (Drawer.room removed under the node-tree model)")
    func estateReanchorToRoom() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate, room: "original-room")

        try await estate.reanchor(rowID: drawer.id, toRoom: "moved-room", now: TestInstant.now)
        let after = try #require(try await estate._peekDrawer(id: drawer.id))
        #expect(try await estate.resolveNodeNames(parentNodeIds: [after.parentNodeId])[after.parentNodeId]?.room == "moved-room")
    }

    @Test("Estate.reanchor: toLattice updates the drawer's lattice anchor")
    func estateReanchorToLattice() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate, lattice: LatticeAnchor.udc("000"))

        try await estate.reanchor(rowID: drawer.id, toLattice: LatticeAnchor.udc("003.000"), now: TestInstant.now)

        let after = try await estate._peekDrawer(id: drawer.id)
        #expect(after?.udcCode == "003.000")
    }

    @Test("Estate.reanchor: room move preserves all three bitmaps")
    func estateReanchorBitmapsPreserved() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)
        let beforeAdj  = drawer.adjectiveBitmap
        let beforeOp   = drawer.operationalBitmap
        let beforeProv = drawer.provenance

        try await estate.reanchor(rowID: drawer.id, toRoom: "new-room", now: TestInstant.now)

        let after = try await estate._peekDrawer(id: drawer.id)
        #expect(after?.adjectiveBitmap == beforeAdj)
        #expect(after?.operationalBitmap == beforeOp)
        #expect(after?.provenance == beforeProv)
    }

    @Test("Estate.reanchor: audit entry is written")
    func estateReanchorAuditEntry() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)
        let countBefore = try await auditEventCount(estate, drawer.id)
        #expect(countBefore == 1)  // genesis

        try await estate.reanchor(rowID: drawer.id, toRoom: "audit-moved-room", now: TestInstant.now)

        let countAfter = try await auditEventCount(estate, drawer.id)
        #expect(countAfter == 2)  // genesis + reanchor
    }

    @Test("Estate.reanchor: simultaneous room and lattice move succeeds")
    func estateReanchorBothRoomAndLattice() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate, room: "room-a",
                                          lattice: LatticeAnchor.udc("100"))

        try await estate.reanchor(
            rowID: drawer.id,
            toRoom: "room-b",
            toLattice: LatticeAnchor.udc("200"),
            now: TestInstant.now
        )

        let after = try #require(try await estate._peekDrawer(id: drawer.id))
        #expect(after.udcCode == "200")
        #expect(try await estate.resolveNodeNames(parentNodeIds: [after.parentNodeId])[after.parentNodeId]?.room == "room-b")
    }

    @Test("Estate.reanchor: moving to a wing updates wing and room")
    func estateReanchorToWingUpdatesWing() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate, room: "origin-room")
        let original = try #require(try await estate.resolveNodeNames(parentNodeIds: [drawer.parentNodeId])[drawer.parentNodeId])

        try await estate.reanchor(rowID: drawer.id, toRoom: "target-room", toWing: "TargetWing", now: TestInstant.now)

        let after = try #require(try await estate._peekDrawer(id: drawer.id))
        let destination = try #require(try await estate.resolveNodeNames(parentNodeIds: [after.parentNodeId])[after.parentNodeId])
        #expect(destination.wing == "TargetWing")
        #expect(destination.room == "target-room")
        #expect(destination.wing != original.wing)
    }
}
