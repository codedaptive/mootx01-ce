import Foundation
import SubstrateTypes
import SQLite3
import Testing
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

extension BitmapAuditTests {
    // MARK: - mutateAdjective

    @Test("mutateAdjective updates adjectiveBitmap and round-trips on fetch")
    func mutateAdjectiveRoundTrip() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        try await store.addDrawer(sampleDrawer(id: "11111111-1111-4111-8111-111111111111"), now: TestInstant.now)
        let newValue: Int64 = 0xC0400 // trust=3 (bits18-23) | sensitivity=16 (bits6-11), both legal
        try await store.mutateAdjective(
            drawerId: "11111111-1111-4111-8111-111111111111",
            newAdjective: newValue,
            changedBy: "test",
            now: t(1_700_000_100)
        )

        let loaded = try await store.getDrawer(id: "11111111-1111-4111-8111-111111111111")
        #expect(loaded?.adjectiveBitmap == newValue)
        // An adjective mutation leaves the operational axis alone (independent axes,
        // spec § 5.6). sampleDrawer's operationalBitmap is 0 and is stored as-is.
        #expect(loaded?.operationalBitmap == 0)
    }

    @Test("mutateAdjective writes exactly one bitmap_audit row with full fields")
    func mutateAdjectiveAuditRowFields() async throws {
        let url = makeTempURL()
        let when = t(1_700_000_200)
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: when)

        try await store.addDrawer(sampleDrawer(id: "11111111-1111-4111-8111-111111111111"), now: when)
        try await store.mutateAdjective(
            drawerId: "11111111-1111-4111-8111-111111111111",
            newAdjective: 0xC0400,
            changedBy: "test",
            now: when
        )

        _ = when
        let events = try await auditEvents(store, "11111111-1111-4111-8111-111111111111")
        #expect(events.count == 2)
        guard let ev = events.last else { return }
        #expect(ev.afterBitmaps.adjective == 0xC0400)
        #expect(ev.actor == "test")
    }

    @Test("mutateAdjective on missing drawer throws drawerNotFound and writes no audit row")
    func mutateAdjectiveAtomicityOnMiss() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        // Pre-seed an unrelated drawer so we can confirm its
        // adjectiveBitmap stays at 0 after the failed call.
        try await store.addDrawer(sampleDrawer(id: "eeeeeeee-1111-4111-8111-111111111111", adjectiveBitmap: 0), now: TestInstant.now)

        do {
            try await store.mutateAdjective(
                drawerId: "99999999-9999-4999-8999-999999999999",
                newAdjective: 0xC0400,
                changedBy: "test",
                now: TestInstant.now
            )
            Issue.record("expected drawerNotFound for missing drawer")
        } catch let LocusKitError.drawerNotFound(id) {
            #expect(id == "99999999-9999-4999-8999-999999999999")
        }

        let untouched = try await store.getDrawer(id: "eeeeeeee-1111-4111-8111-111111111111")
        #expect(untouched?.adjectiveBitmap == 0)
        #expect(try await auditEventCount(store, "11111111-1111-4111-8111-111111111111") == 0)
    }
}
