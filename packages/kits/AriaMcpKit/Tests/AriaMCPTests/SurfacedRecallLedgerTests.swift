// SurfacedRecallLedgerTests.swift — unit tests for SurfacedRecallLedger: records, overwrites and looks up surfaced IDs.

import Testing
import Foundation
@testable import AriaMCP

/// Unit tests for SurfacedRecallLedger. No kit or estate required.
///
/// `.serialized`: actor state; keep sequential for determinism.
@Suite("SurfacedRecallLedger", .serialized)
struct SurfacedRecallLedgerTests {

    @Test func emptyLedgerContainsNothing() async {
        let ledger = SurfacedRecallLedger()
        let found = await ledger.entry(for: "some-id")
        #expect(found == nil)
        let has = await ledger.contains("some-id")
        #expect(!has)
    }

    @Test func recordSurfacedStoresEntries() async {
        let ledger = SurfacedRecallLedger()
        let now = Date()
        await ledger.recordSurfaced(["id-1", "id-2", "id-3"], at: now)
        let e1 = await ledger.entry(for: "id-1")
        #expect(e1 != nil)
        #expect(e1?.drawerID == "id-1")
        let e2 = await ledger.entry(for: "id-2")
        #expect(e2 != nil)
        let e3 = await ledger.entry(for: "id-3")
        #expect(e3 != nil)
    }

    @Test func containsReturnsTrueAfterRecord() async {
        let ledger = SurfacedRecallLedger()
        let now = Date()
        await ledger.recordSurfaced(["abc"], at: now)
        let has = await ledger.contains("abc")
        #expect(has)
        let hasNot = await ledger.contains("xyz")
        #expect(!hasNot)
    }

    @Test func laterRecordOverwritesSurfacedAt() async {
        let ledger = SurfacedRecallLedger()
        let t1 = Date(timeIntervalSinceNow: -100)
        let t2 = Date()
        await ledger.recordSurfaced(["id-1"], at: t1)
        await ledger.recordSurfaced(["id-1"], at: t2)
        let entry = await ledger.entry(for: "id-1")
        // Later surfacedAt wins: the stored time is the recent one, not the one 100 s ago.
        #expect(abs(entry?.surfacedAt.timeIntervalSinceNow ?? 999) < 5)
    }

    @Test func unknownIdReturnsNilEvenAfterOtherRecords() async {
        let ledger = SurfacedRecallLedger()
        await ledger.recordSurfaced(["x", "y"], at: Date())
        let missing = await ledger.entry(for: "z")
        #expect(missing == nil)
    }

    @Test func emptyIdListIsNoop() async {
        let ledger = SurfacedRecallLedger()
        await ledger.recordSurfaced([], at: Date())
        // Nothing should be stored; a subsequent lookup returns nil.
        let e = await ledger.entry(for: "")
        #expect(e == nil)
    }
}
