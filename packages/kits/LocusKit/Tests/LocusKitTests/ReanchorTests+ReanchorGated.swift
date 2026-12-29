// ReanchorTests+ReanchorGated.swift: the DrawerStore.reanchorGated tests of ReanchorTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension ReanchorTests {

    // MARK: - DrawerStore.reanchorGated — room move

    @Test("reanchorGated: room move leaves lattice anchor unchanged")
    func reanchorGatedRoomMove() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate, room: "room-original",
                                          lattice: LatticeAnchor(udcCode: "000.100"))

        try await estate.store.reanchorGated(
            drawerId: drawer.id,
            toRoom: "room-new",
            toLattice: nil,
            changedBy: "test",
            reason: "room move test",
            now: t(1_700_000_500)
        )

        let after = try await estate.store.getDrawer(id: drawer.id)
        // Lattice anchor unchanged.
        #expect(after?.udcCode == "000.100")
    }

    @Test("reanchorGated: room move leaves all three bitmaps unchanged")
    func reanchorGatedRoomMoveBitmapsUnchanged() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)
        let beforeAdj  = drawer.adjectiveBitmap
        let beforeOp   = drawer.operationalBitmap
        let beforeProv = drawer.provenance

        try await estate.store.reanchorGated(
            drawerId: drawer.id,
            toRoom: "room-moved",
            toLattice: nil,
            changedBy: "test",
            now: t(1_700_000_500)
        )

        let after = try await estate.store.getDrawer(id: drawer.id)
        #expect(after?.adjectiveBitmap == beforeAdj)
        #expect(after?.operationalBitmap == beforeOp)
        #expect(after?.provenance == beforeProv)
    }

    // MARK: - DrawerStore.reanchorGated — lattice move

    @Test("reanchorGated: updating lattice anchor reflects in getDrawer")
    func reanchorGatedLatticeMove() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate, lattice: LatticeAnchor.udc("000"))

        try await estate.store.reanchorGated(
            drawerId: drawer.id,
            toRoom: nil,
            toLattice: LatticeAnchor(
                udcCode: "003.456",
                udcFacets: "030",
                wikidataQID: "Q12345",
                wikidataQidsSecondary: nil
            ),
            changedBy: "test",
            now: t(1_700_000_500)
        )

        let after = try await estate.store.getDrawer(id: drawer.id)
        #expect(after?.udcCode == "003.456")
        #expect(after?.udcFacets == "030")
        #expect(after?.wikidataQID == "Q12345")
        #expect(after?.wikidataQidsSecondary == nil)
    }

    @Test("reanchorGated: lattice move leaves all three bitmaps unchanged")
    func reanchorGatedLatticeBitmapsUnchanged() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)
        let beforeAdj  = drawer.adjectiveBitmap
        let beforeOp   = drawer.operationalBitmap
        let beforeProv = drawer.provenance

        try await estate.store.reanchorGated(
            drawerId: drawer.id,
            toRoom: nil,
            toLattice: LatticeAnchor.udc("003.000"),
            changedBy: "test",
            now: t(1_700_000_500)
        )

        let after = try await estate.store.getDrawer(id: drawer.id)
        #expect(after?.adjectiveBitmap == beforeAdj)
        #expect(after?.operationalBitmap == beforeOp)
        #expect(after?.provenance == beforeProv)
    }

    // MARK: - DrawerStore.reanchorGated — audit event written

    @Test("reanchorGated: audit event count increments by 1")
    func reanchorGatedAuditEventAppended() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)
        let countBefore = try await auditEventCount(estate, drawer.id)
        #expect(countBefore == 1)  // genesis capture event

        try await estate.store.reanchorGated(
            drawerId: drawer.id,
            toRoom: "room-moved",
            toLattice: nil,
            changedBy: "test",
            now: t(1_700_000_500)
        )

        let countAfter = try await auditEventCount(estate, drawer.id)
        #expect(countAfter == 2)  // genesis + reanchor event
    }

    // MARK: - DrawerStore.reanchorGated — not found

    @Test("reanchorGated: absent row throws drawerNotFound")
    func reanchorGatedAbsentRowThrows() async throws {
        let (estate, _) = try await makeEstate()

        await #expect(throws: LocusKitError.self) {
            try await estate.store.reanchorGated(
                drawerId: Self.idAbsent,
                toRoom: "room-new",
                toLattice: nil,
                changedBy: "test",
                now: t(1_700_000_100)
            )
        }
    }
}
