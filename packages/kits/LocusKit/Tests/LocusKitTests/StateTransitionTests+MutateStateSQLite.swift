import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

// The mutateState SQLite tests, part of StateTransitionTests.
extension StateTransitionTests {

    // MARK: - mutateState SQLite tests

    @Test("mutateState: legal mutation persists and writes one audit row")
    func mutateStatePersistsAndAudits() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        try await store.addDrawer(sampleDrawer(id: Self.idD1, adjectiveBitmap: 0), now: TestInstant.now) // .active

        try await store.mutateState(
            drawerId: Self.idD1,
            to: .withdrawn,
            via: .retract,
            changedBy: "test",
            now: t(1_700_000_500)
        )

        let fetched = try await store.getDrawer(id: Self.idD1)
        #expect(fetched?.state == .withdrawn)

        // Two events: the genesis capture, then the withdraw. The gate
        // sealed both; the second event's afterBitmaps carry the withdrawn state
        // in the 6-bit state field (snapshots, not deltas).
        let count = try await auditEventCount(store, Self.idD1)
        #expect(count == 2)
        let events = try await store.auditEventsForRow(UUID(uuidString: Self.idD1)!)
        #expect((events.last?.afterBitmaps.adjective ?? -1) & 0x3F == 18) // withdrawn
    }

    @Test("mutateState: preserves upper adjectiveBitmap bits, flips only bits 0–3")
    func mutateStatePreservesUpperBits() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        // Upper bits encode trust/sensitivity/exportability and must survive
        // the state mutation untouched.
        // Gate-legal upper bits: sensitivity=elevated(16) at bits 6-11 and
        // trust=observed(1) at bits 18-23. The gate rejects out-of-range enum
        // values in these fields.
        let upper: Int64 = (16 << 6) | (1 << 18)
        let initial = upper | 0 // active in low bits
        try await store.addDrawer(sampleDrawer(id: Self.idD2, adjectiveBitmap: initial), now: TestInstant.now)

        try await store.mutateState(
            drawerId: Self.idD2,
            to: .decayed,
            via: .decay,
            changedBy: "test",
            now: t(1_700_000_600)
        )

        let fetched = try await store.getDrawer(id: Self.idD2)
        #expect(fetched?.state == .decayed)
        // Upper bits (outside the 6-bit state field, mask ~0x3F) unchanged.
        let bitmap = fetched?.adjectiveBitmap ?? -1
        #expect(bitmap & ~Int64(0x3F) == upper)
        #expect(bitmap & 0x3F == Int64(State.decayed.rawValue))
    }

    @Test("mutateState: illegal mutation throws, leaves state and audit table unchanged")
    func mutateStateIllegalThrowsAtomically() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        try await store.addDrawer(sampleDrawer(id: Self.idD3, adjectiveBitmap: 0), now: TestInstant.now) // .active

        await #expect(throws: LocusKitError.self) {
            // active → pending is not in cookbook §9.2's transition map
            // (no verb produces pending from active; pending is an
            // entry-only state).
            try await store.mutateState(
                drawerId: Self.idD3,
                to: .pending,
                via: .observe,
                changedBy: "test",
                now: t(1_700_000_700)
            )
        }

        let fetched = try await store.getDrawer(id: Self.idD3)
        #expect(fetched?.state == .active)
        // Only the genesis capture event; the rejected mutation appended none.
        let count = try await auditEventCount(store, Self.idD3)
        #expect(count == 1)
    }

    @Test("mutateState: terminal lock — tombstoned cannot revive to active")
    func mutateStateTerminalLock() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        try await store.addDrawer(sampleDrawer(id: Self.idD4, adjectiveBitmap: 0), now: TestInstant.now) // .active

        // Legal: active → tombstoned via expunge.
        try await store.mutateState(
            drawerId: Self.idD4,
            to: .tombstoned,
            via: .tombstone,
            changedBy: "test",
            now: t(1_700_000_800)
        )
        let mid = try await store.getDrawer(id: Self.idD4)
        #expect(mid?.state == .tombstoned)

        // Illegal: tombstoned to active via revive.
        await #expect(throws: LocusKitError.self) {
            try await store.mutateState(
                drawerId: Self.idD4,
                to: .active,
                via: .observe,
                changedBy: "test",
                now: t(1_700_000_900)
            )
        }

        let after = try await store.getDrawer(id: Self.idD4)
        #expect(after?.state == .tombstoned)
        // Two events: the genesis capture and the legal expunge.
        // The failed revive added none.
        let count = try await auditEventCount(store, Self.idD4)
        #expect(count == 2)
    }

    @Test("mutateState: missing drawer throws drawerNotFound")
    func mutateStateMissingDrawer() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        await #expect(throws: LocusKitError.drawerNotFound(id: Self.idAbsent)) {
            try await store.mutateState(
                drawerId: Self.idAbsent,
                to: .withdrawn,
                via: .retract,
                changedBy: "test",
                now: t(1_700_001_000)
            )
        }
    }
}
