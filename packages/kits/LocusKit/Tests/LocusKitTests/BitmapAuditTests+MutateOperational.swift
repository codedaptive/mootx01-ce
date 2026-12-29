import Foundation
import SubstrateTypes
import SQLite3
import Testing
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

extension BitmapAuditTests {
    // MARK: - mutateOperational

    @Test("mutateOperational updates operationalBitmap and round-trips on fetch")
    func mutateOperationalRoundTrip() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        try await store.addDrawer(sampleDrawer(id: "11111111-1111-4111-8111-111111111111"), now: TestInstant.now)
        let newValue: Int64 = 0x102 // capture_channel=2 | content_kind=4, both legal
        try await store.mutateOperational(
            drawerId: "11111111-1111-4111-8111-111111111111",
            newOperational: newValue,
            changedBy: "test",
            now: t(1_700_000_100)
        )

        let loaded = try await store.getDrawer(id: "11111111-1111-4111-8111-111111111111")
        // The gate RMW applies the new value across the declared operational slots. The
        // prior value is 0 and spanIndexed (bit 27) is clear in newValue, so the stored
        // value is newValue exactly.
        #expect(loaded?.operationalBitmap == newValue)
        // Adjective bitmap untouched — independent axis per spec § 5.6.
        #expect(loaded?.adjectiveBitmap == 0)
    }

    @Test("mutateOperational writes exactly one bitmap_audit row with full fields")
    func mutateOperationalAuditRowFields() async throws {
        let url = makeTempURL()
        let when = t(1_700_000_200)
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: when)

        try await store.addDrawer(sampleDrawer(id: "11111111-1111-4111-8111-111111111111"), now: when)
        try await store.mutateOperational(
            drawerId: "11111111-1111-4111-8111-111111111111",
            newOperational: 0x102,
            changedBy: "test",
            now: when
        )

        _ = when
        let events = try await auditEvents(store, "11111111-1111-4111-8111-111111111111")
        #expect(events.count == 2)
        guard let ev = events.last else { return }
        // The prior bitmap is 0, so the gate RMW stores 0x102 exactly.
        #expect(ev.afterBitmaps.operational == 0x102)
        #expect(ev.actor == "test")
    }

    @Test("mutateOperational on missing drawer throws drawerNotFound and writes no audit row")
    func mutateOperationalAtomicityOnMiss() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        try await store.addDrawer(sampleDrawer(id: "eeeeeeee-1111-4111-8111-111111111111", operationalBitmap: 0), now: TestInstant.now)

        do {
            try await store.mutateOperational(
                drawerId: "99999999-9999-4999-8999-999999999999",
                newOperational: 0x102,
                changedBy: "test",
                now: TestInstant.now
            )
            Issue.record("expected drawerNotFound for missing drawer")
        } catch let LocusKitError.drawerNotFound(id) {
            #expect(id == "99999999-9999-4999-8999-999999999999")
        }

        let untouched = try await store.getDrawer(id: "eeeeeeee-1111-4111-8111-111111111111")
        // The failed mutateOperational targeted another id, so this row keeps its seeded 0.
        #expect(untouched?.operationalBitmap == 0)
        #expect(try await auditEventCount(store, "11111111-1111-4111-8111-111111111111") == 0)
    }
}
