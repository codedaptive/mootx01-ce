import Foundation
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

extension ExpungeTests {

    // MARK: - DrawerStore.expungeGated happy path

    @Test("expungeGated: active row → tombstoned + bit 26 set + content zeroed + tombstonedAt set + audit event appended")
    func expungeGatedHappyPath() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        try await store.addDrawer(sampleDrawer(id: Self.idActive), now: TestInstant.now)

        // Before: active, content non-empty, no tombstone, bit 26 clear.
        let before = try await store.getDrawer(id: Self.idActive)
        #expect(before?.state == .active)
        #expect(before?.content == "content-\(Self.idActive)")
        #expect(before?.tombstonedAt == nil)
        #expect(before?.dreamingRecalcRequired == false)
        let countBefore = try await auditEventCount(store, Self.idActive)
        #expect(countBefore == 1)  // genesis capture event

        try await store.expungeGated(
            drawerId: Self.idActive,
            changedBy: "test",
            reason: "GDPR delete request 2026-05-29",
            now: t(1_700_000_500)
        )

        let after = try await store.getDrawer(id: Self.idActive)
        #expect(after?.state == .tombstoned)
        #expect(after?.content == "")
        #expect(after?.tombstonedAt != nil)
        #expect(after?.dreamingRecalcRequired == true)
        let countAfter = try await auditEventCount(store, Self.idActive)
        #expect(countAfter == 2)  // genesis + expunge event
    }

    @Test("expungeGated: bits 24 and 25 of prior flags are preserved when bit 26 is set")
    func expungeGatedPreservesOtherFlagBits() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        // Capture an active row with bit 24 (state_extension) and bit 25
        // (lineage_clustering) already set. Expunge must preserve both
        // and add bit 26 on top.
        let withFlags: Int64 = (1 << 24) | (1 << 25)
        try await store.addDrawer(sampleDrawer(id: Self.idActive, adjectiveBitmap: withFlags), now: TestInstant.now)

        try await store.expungeGated(
            drawerId: Self.idActive,
            changedBy: "test",
            reason: nil,
            now: t(1_700_000_500)
        )
        let after = try await store.getDrawer(id: Self.idActive)
        let postBitmap = after?.adjectiveBitmap ?? 0
        #expect(postBitmap & (1 << 24) != 0)
        #expect(postBitmap & (1 << 25) != 0)
        #expect(postBitmap & (1 << 26) != 0)
        #expect(after?.dreamingRecalcRequired == true)
    }

    // MARK: - DrawerStore.expungeGated rejection paths

    @Test("expungeGated: accepted row is refused (S-3: a drawer that was ever accepted is never expunged)")
    func expungeGatedRejectsAccepted() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        // Capture as active with trust=canonical baked in (raw 3 at
        // shift 18 = 3 << 18 = 0x0C0000). S-1 (cookbook §9.5) admits an
        // accepted row only at trust canonical, derived or proposed (raw 3-5),
        // so the promote transition would otherwise be refused with a
        // basisViolation.
        try await store.addDrawer(sampleDrawer(id: Self.idAccepted, adjectiveBitmap: 3 << 18), now: TestInstant.now)
        try await store.mutateState(
            drawerId: Self.idAccepted,
            to: .accepted,
            via: .promote,
            changedBy: "test",
            now: t(1_700_000_100)
        )
        let mid = try await store.getDrawer(id: Self.idAccepted)
        #expect(mid?.state == .accepted)

        // Expunge of an accepted row: the S-3 row check refuses it before the
        // gate (LOCUSKIT_SPEC § S-3 protects the row).
        await #expect(throws: LocusKitError.disciplineViolation(
            from: Int(State.accepted.rawValue), to: Int(State.tombstoned.rawValue),
            reason: DrawerStore.everAcceptedExpungeRefusal)) {
            try await store.expungeGated(
                drawerId: Self.idAccepted,
                changedBy: "test",
                reason: nil,
                now: t(1_700_000_200)
            )
        }

        // State unchanged; audit log gained no extra event from the refused write.
        let after = try await store.getDrawer(id: Self.idAccepted)
        #expect(after?.state == .accepted)
        #expect(after?.dreamingRecalcRequired == false)
        let count = try await auditEventCount(store, Self.idAccepted)
        #expect(count == 2)  // capture + promote, no expunge
    }

    @Test("expungeGated: non-existent row throws drawerNotFound")
    func expungeGatedRejectsAbsent() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        await #expect(throws: LocusKitError.self) {
            try await store.expungeGated(
                drawerId: Self.idAbsent,
                changedBy: "test",
                reason: nil,
                now: t(1_700_000_100)
            )
        }
    }
}
