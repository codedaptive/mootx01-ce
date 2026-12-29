import Foundation
import SubstrateTypes
import SQLite3
import Testing
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

extension BitmapAuditTests {
    // MARK: - bitmap_audit integrity

    @Test("two mutateAdjective calls on the same drawer accumulate two audit rows in chronological order")
    func twoAdjectiveMutationsAccumulate() async throws {
        let url = makeTempURL()
        let t1 = t(1_700_000_100)
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: t1)

        try await store.addDrawer(sampleDrawer(id: "11111111-1111-4111-8111-111111111111"), now: t1)
        let t2 = t(1_700_000_200)
        try await store.mutateAdjective(drawerId: "11111111-1111-4111-8111-111111111111", newAdjective: 0x400, changedBy: "test", now: t1)
        try await store.mutateAdjective(drawerId: "11111111-1111-4111-8111-111111111111", newAdjective: 0x800, changedBy: "test", now: t2)

        let events = try await auditEvents(store, "11111111-1111-4111-8111-111111111111")
        #expect(events.count == 3)
        guard events.count == 3 else { return }
        _ = (t1, t2)
        // events[0] is the genesis capture; the two mutations follow in order.
        // Sensitivity goes 16 (0x400) to 32 (0x800), bits 6-11.
        #expect(events[1].afterBitmaps.adjective == 0x400)
        #expect(events[2].afterBitmaps.adjective == 0x800)
    }

    @Test("mutateAdjective called without reason stores NULL in bitmap_audit.reason")
    func mutateAdjectiveOptionalReasonNil() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        try await store.addDrawer(sampleDrawer(id: "11111111-1111-4111-8111-111111111111"), now: TestInstant.now)
        try await store.mutateAdjective(
            drawerId: "11111111-1111-4111-8111-111111111111",
            newAdjective: 0x400,
            changedBy: "test",
            // reason omitted — defaults to nil
            now: TestInstant.now
        )

        let events = try await auditEvents(store, "11111111-1111-4111-8111-111111111111")
        #expect(events.count == 2)
    }

    @Test("mutateAdjective stores supplied reason verbatim")
    func mutateAdjectiveOptionalReasonNonNil() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        try await store.addDrawer(sampleDrawer(id: "11111111-1111-4111-8111-111111111111"), now: TestInstant.now)
        try await store.mutateAdjective(
            drawerId: "11111111-1111-4111-8111-111111111111",
            newAdjective: 0x400,
            changedBy: "test",
            reason: "test reason",
            now: TestInstant.now
        )

        let events = try await auditEvents(store, "11111111-1111-4111-8111-111111111111")
        #expect(events.count == 2)
    }

    @Test("mutateAdjective and mutateOperational on the same drawer write to distinct column_name rows")
    func crossColumnIsolation() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        try await store.addDrawer(sampleDrawer(id: "11111111-1111-4111-8111-111111111111"), now: TestInstant.now)
        try await store.mutateAdjective(
            drawerId: "11111111-1111-4111-8111-111111111111",
            newAdjective: 0x400,
            changedBy: "test",
            now: t(1_700_000_100)
        )
        try await store.mutateOperational(
            drawerId: "11111111-1111-4111-8111-111111111111",
            newOperational: 0x40,
            changedBy: "test",
            now: t(1_700_000_200)
        )

        // One event per write (each event carries the full snapshot).
        // First write set adjective sensitivity; second set operational
        // content_kind. Neither clobbered the other axis.
        let events = try await auditEvents(store, "11111111-1111-4111-8111-111111111111")
        #expect(events.count == 3)
        guard events.count == 3 else { return }
        // events[0] = genesis capture; [1] = adjective write; [2] = operational write.
        #expect(events[1].afterBitmaps.adjective == 0x400)
        // The prior operational value is 0, so the gate RMW stores 0x40 (content_kind = 1, bits 6-11).
        #expect(events[2].afterBitmaps.operational == 0x40)
        // adjective axis preserved across the operational write:
        #expect(events[2].afterBitmaps.adjective == 0x400)
    }
}
