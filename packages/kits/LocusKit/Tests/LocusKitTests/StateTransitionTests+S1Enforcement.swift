import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import LocusKit

// S-1 enforcement on mutateState, part of StateTransitionTests.
extension StateTransitionTests {

    // MARK: - S-1 enforcement (SUBSTRATELIB_SPEC § 5.2 S-1)

    @Test("S-1: mutateState rejects promote→accepted when trust < canonical")
    func mutateStateS1RejectsLowTrustPromote() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        // Cookbook §2.3: state at bits 0-5 (active = raw 0), trust at
        // bits 18-23. Trust=.observed (raw 1) is BELOW canonical (raw 3),
        // so promoting to .accepted must violate S-1.
        let lowTrustAdjective: Int64 = (1 << 18)   // state=active, trust=observed
        try await store.addDrawer(
            sampleDrawer(id: Self.idD1, adjectiveBitmap: lowTrustAdjective), now: TestInstant.now
        )

        await #expect(throws: LocusKitError.self) {
            try await store.mutateState(
                drawerId: Self.idD1,
                to: .accepted,
                via: .promote,
                changedBy: "test",
                now: t(1_700_000_700)
            )
        }

        // Row state unchanged after rejected mutation.
        let after = try await store.getDrawer(id: Self.idD1)
        #expect(after?.state == .active)
        #expect(after?.trust == .observed)
    }

    // S-1 at the store gate itself: SubstrateLib admits an accepted row only at
    // trust raw 3, 4 or 5. Raw 6 (ambient) and raw 7 (undeclared; no Trust case)
    // are refused by mutateState, not only by the estate accept pre-check.
    @Test("S-1: mutateState refuses promote→accepted at trust raw 6 (ambient) and 7 (undeclared)",
          arguments: [Int64(6), Int64(7)])
    func mutateStateS1RefusesAmbientAndUndeclaredPromote(_ trustRaw: Int64) async throws {
        let url = makeTempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: TestInstant.now)
        // The add gate refuses trust raws 6 and 7 as field values, so file at
        // trust 0 and write the raw straight to storage below the gate. The
        // promote's gate checks only the values a write sets, so the refusal
        // comes from the S-1 validate step.
        try await store.addDrawer(sampleDrawer(id: Self.idD1), now: TestInstant.now)
        _ = try await storage.rowStore.update(
            table: "drawers",
            values: ["adjectiveBitmap": .bitmap(trustRaw << 18)],
            where: .eq(Column(table: "drawers", name: "id"), .text(Self.idD1))
        )

        let thrown = await #expect(throws: LocusKitError.self) {
            try await store.mutateState(
                drawerId: Self.idD1,
                to: .accepted,
                via: .promote,
                changedBy: "test",
                now: t(1_700_000_700)
            )
        }
        if case .invalidContent(let message)? = thrown {
            #expect(message.contains("S-1"), "trust raw \(trustRaw): the refusal names S-1, got: \(message)")
        } else {
            Issue.record("trust raw \(trustRaw): expected LocusKitError.invalidContent, got \(String(describing: thrown))")
        }

        // Row state unchanged after rejected mutation.
        let after = try await store.getDrawer(id: Self.idD1)
        #expect(after?.state == .active)
    }

    @Test("S-1: mutateState accepts promote→accepted when trust is canonical, derived or proposed")
    func mutateStateS1AcceptsCanonicalTrustPromote() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        // Trust=.canonical (raw 3) satisfies S-1: accepted admits only
        // trust raw 3, 4 and 5 (canonical, derived, proposed).
        let canonicalTrustAdjective: Int64 = (3 << 18)
        try await store.addDrawer(
            sampleDrawer(id: Self.idD2, adjectiveBitmap: canonicalTrustAdjective), now: TestInstant.now
        )

        try await store.mutateState(
            drawerId: Self.idD2,
            to: .accepted,
            via: .promote,
            changedBy: "test",
            now: t(1_700_000_700)
        )

        let after = try await store.getDrawer(id: Self.idD2)
        #expect(after?.state == .accepted)
        #expect(after?.trust == .canonical)
    }
}
