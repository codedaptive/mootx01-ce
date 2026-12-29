import Foundation
import Testing
@testable import LocusKit

extension ConsolidationTransactionTests {
    // MARK: - Pre-condition rejection

    @Test("consolidateTransactionally rejects fewer than 3 constituents (D5)")
    func consolidate_rejectsLessThan3Constituents() async throws {
        let (store, url) = try await makeStore()
        let d1 = episodicDrawer(id: "d1")
        let d2 = episodicDrawer(id: "d2")
        try await store.addDrawer(d1, now: TestInstant.now)
        try await store.addDrawer(d2, now: TestInstant.now)
        let vague = vagueDrawer(id: "v1")
        await #expect(throws: (any Error).self) {
            try await store.consolidateTransactionally(
                vagueDrawer: vague,
                constituentIDs: [d1.id, d2.id],
                addedBy: "newton",
                now: t(1_700_002_000)
            )
        }
    }

    @Test("consolidateTransactionally rejects drawer without isVague bit (bit 20 must be set)")
    func consolidate_rejectsNonVagueDrawer() async throws {
        let (store, url) = try await makeStore()
        let d1 = episodicDrawer(id: "c1")
        let d2 = episodicDrawer(id: "c2")
        let d3 = episodicDrawer(id: "c3")
        try await store.addDrawer(d1, now: TestInstant.now)
        try await store.addDrawer(d2, now: TestInstant.now)
        try await store.addDrawer(d3, now: TestInstant.now)
        // Pass a non-vague drawer as the vagueDrawer parameter.
        let notVague = episodicDrawer(id: "notVague")
        await #expect(throws: (any Error).self) {
            try await store.consolidateTransactionally(
                vagueDrawer: notVague,
                constituentIDs: [d1.id, d2.id, d3.id],
                addedBy: "newton",
                now: t(1_700_002_000)
            )
        }
    }
}
