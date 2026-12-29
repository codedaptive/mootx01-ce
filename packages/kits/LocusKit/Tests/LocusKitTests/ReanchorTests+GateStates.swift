// ReanchorTests+GateStates.swift: the reanchor tests across the states the gate admits and refuses, with their fixtures.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension ReanchorTests {

    /// Fresh estate on a unique temp path, with the storage handle it was created on.
    /// The pending fixture stages its state through a raw row write, which needs the handle.
    private func makeEstateWithStorage() async throws -> (Estate, any Storage) {
        let url = makeTempURL()
        let storage: any Storage = TestStorage.sqlite(url)
        let estate = try await Estate.create(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: TestInstant.now
        )
        return (estate, storage)
    }

    /// Raw state write for fixtures. No verb reaches `.pending`, so the state slot
    /// (adjective bits 0-5) is written straight to storage, as MutateMutationKindTests does.
    private func stageRawState(_ state: State, drawer: Drawer, storage: any Storage) async throws {
        let bitmap = (drawer.adjectiveBitmap & ~Int64(63)) | Int64(state.rawValue)
        _ = try await storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .bitmap(bitmap)],
            where: .eq(Column(table: "drawers", name: "id"), .text(drawer.id)))
    }

    /// Reanchors a drawer in a state the gate admits and checks what the admitted path writes:
    /// the state and the three bitmaps are unchanged, the new lattice anchor reads back, and
    /// exactly one audit event with verb "mutate" is appended to the row.
    private func assertReanchorAdmitted(_ estate: Estate, id: String, state: State) async throws {
        let before = try #require(try await estate._peekDrawer(id: id))
        #expect(before.state == state, "fixture: drawer is \(state)")
        let countBefore = try await auditEventCount(estate, id)

        try await estate.reanchor(rowID: id, toLattice: LatticeAnchor.udc("003.000"), now: TestInstant.now)

        let after = try #require(try await estate._peekDrawer(id: id))
        #expect(after.state == state)
        #expect(after.udcCode == "003.000")
        #expect(after.adjectiveBitmap == before.adjectiveBitmap)
        #expect(after.operationalBitmap == before.operationalBitmap)
        #expect(after.provenance == before.provenance)
        #expect(try await auditEventCount(estate, id) == countBefore + 1)
        let events = try await estate.store.auditEventsForRow(UUID(uuidString: id)!)
        #expect(events.last?.verb == "mutate")
    }

    // MARK: - Reanchor across the states the gate admits and refuses

    /// A pending drawer: the gate admits `mutate` as a self-loop on pending, so the
    /// reanchor lands with the state and bitmaps unchanged and one mutate audit event.
    @Test("reanchor on a pending drawer keeps the bitmaps and writes one mutate audit row")
    func reanchorOnPendingDrawerKeepsBitmapsAndWritesOneMutate() async throws {
        let (estate, storage) = try await makeEstateWithStorage()
        let drawer = try await captureOne(estate: estate)
        try await stageRawState(.pending, drawer: drawer, storage: storage)
        try await assertReanchorAdmitted(estate, id: drawer.id, state: .pending)
    }

    /// A contested drawer, reached through the `.contest` verb: admitted as a
    /// self-loop on contested, so the same bitmap and one-mutate contract holds.
    @Test("reanchor on a contested drawer keeps the bitmaps and writes one mutate audit row")
    func reanchorOnContestedDrawerKeepsBitmapsAndWritesOneMutate() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)
        try await estate.mutate(rowID: drawer.id, kind: .contest, now: TestInstant.now)
        try await assertReanchorAdmitted(estate, id: drawer.id, state: .contested)
    }

    /// An accepted drawer: accept requires trust canonical, derived or proposed (S-1),
    /// so trust is lifted to canonical first. The gate admits `mutate` on accepted.
    @Test("reanchor on an accepted drawer keeps the bitmaps and writes one mutate audit row")
    func reanchorOnAcceptedDrawerKeepsBitmapsAndWritesOneMutate() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate)
        try await estate.mutate(rowID: drawer.id, kind: .correctTrust(.canonical), now: TestInstant.now)
        try await estate.mutate(rowID: drawer.id, kind: .accept, now: TestInstant.now)
        try await assertReanchorAdmitted(estate, id: drawer.id, state: .accepted)
    }

    /// A withdrawn drawer: the gate refuses `mutate` on withdrawn. The refusal is
    /// `invalidContent` with the "reanchor rejected by gate: " prefix, and nothing is
    /// written: the lattice anchor, the bitmaps and the audit count are all unchanged.
    @Test("reanchor on a withdrawn drawer is refused by the gate and writes nothing")
    func reanchorOnWithdrawnDrawerIsRefusedAndWritesNothing() async throws {
        let (estate, _) = try await makeEstate()
        let drawer = try await captureOne(estate: estate, lattice: LatticeAnchor.udc("000"))
        try await estate.withdraw(rowID: drawer.id, now: TestInstant.now)
        let before: Drawer = try #require(try await estate._peekDrawer(id: drawer.id))
        #expect(before.state == State.withdrawn, "fixture: drawer is withdrawn")
        let countBefore = try await auditEventCount(estate, drawer.id)

        let thrown = await #expect(throws: LocusKitError.self) {
            try await estate.reanchor(rowID: drawer.id, toLattice: LatticeAnchor.udc("003.000"), now: TestInstant.now)
        }
        guard case .invalidContent(let message)? = thrown else {
            Issue.record("expected .invalidContent, got \(String(describing: thrown))")
            return
        }
        #expect(message.hasPrefix("reanchor rejected by gate: "))

        let after = try #require(try await estate._peekDrawer(id: drawer.id))
        #expect(after.udcCode == "000")
        #expect(after.adjectiveBitmap == before.adjectiveBitmap)
        #expect(after.operationalBitmap == before.operationalBitmap)
        #expect(after.provenance == before.provenance)
        #expect(try await auditEventCount(estate, drawer.id) == countBefore)
    }
}
