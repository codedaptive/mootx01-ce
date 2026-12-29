// TombstoneCeilingTests+SensitivityUnlock.swift
// Tests for DrawerStore.expungeGated under a sensitivity unlock: off-tier, raced, sibling and accepted
// records above the unlock are skipped and counted in skippedAboveUnlock.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

extension TombstoneCeilingTests {

    /// A target stored at the off-tier raw 40 reads up as secret, so a caller
    /// unlocked to `.elevated` skips it: zero tombstoned, one skipped, no
    /// error, the row byte-identical. A decode that read 40 as `.normal` would
    /// fall below the `.elevated` unlock and tombstone it.
    @Test("a target at off-tier raw 40 under an elevated unlock is skipped and counted, not tombstoned")
    func offTierTargetIsSkipped() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: now)
        let target = drawer("off-tier target content")
        try await store.addDrawer(target, now: now)
        try await overwrite(storage, target.id, ["adjectiveBitmap": .bitmap(40 << 6)])
        let before = try await row(storage, target.id)

        let outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                   reason: "off-tier", now: now, sealAudit: false,
                                                   sensitivityCeiling: .elevated)

        #expect(outcome.skippedAboveUnlock == 1, "the target is counted")
        #expect(outcome.scrubbedIDs.isEmpty, "nothing tombstoned")
        #expect(outcome.refusedSiblingIDs.isEmpty, "a skipped record is never named")
        #expect(outcome.auditEvent == nil, "no event was produced")
        #expect(try await row(storage, target.id).values == before.values, "left byte-identical")
        #expect(try await store.auditEventsForRow(try #require(UUID(uuidString: target.id)))
            .allSatisfy { $0.verb != "tombstone" }, "no tombstone event")
    }

    /// A peer raises the target to secret as the tombstone opens its
    /// transaction (the store's own transaction stages the race). The check
    /// reads the tier inside that transaction, so it sees secret and skips
    /// the target; a check outside it would have tombstoned a secret row.
    @Test("a target raised to secret between the read and the tombstone is skipped")
    func targetRaisedToSecretIsSkipped() async throws {
        let url = TestStorage.tempURL()
        let base = TestStorage.sqlite(url)
        let racing = RacingStorage(base: base)
        let store = try await DrawerStore(storage: racing, now: now)
        let target = drawer("raced target content")
        try await store.addDrawer(target, now: now)
        let seen = try #require(try await store.getDrawer(id: target.id))
        #expect(seen.adjectiveSensitivityReadUp == .normal, "the caller sees a normal row")
        guard case .some(.bitmap(let adjective)) = try await row(base, target.id)["adjectiveBitmap"] else {
            Issue.record("no adjectiveBitmap"); return
        }
        // Bits 6-11 carry the tier (cookbook §2.3): set them to secret (48).
        let raised = (adjective & ~(Int64(63) << 6)) | (Int64(AdjectiveSensitivity.secret.rawValue) << 6)
        racing.stage(id: target.id, values: ["adjectiveBitmap": .bitmap(raised)])

        let outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                   reason: "racing tombstone", now: now,
                                                   sensitivityCeiling: .elevated)

        #expect(racing.applied, "the race was applied")
        #expect(outcome.skippedAboveUnlock == 1)
        #expect(outcome.scrubbedIDs.isEmpty)
        let after = try await row(base, target.id)
        #expect(after["content"] == .text("raced target content"), "content kept")
        #expect(after["adjectiveBitmap"] == .bitmap(raised), "still secret, not tombstoned")
    }

    /// A sibling above the unlock is skipped and counted, never named, and the
    /// target within the unlock is still tombstoned.
    @Test("a sibling above the unlock is skipped and counted while the target is tombstoned")
    func siblingAboveTheUnlockIsSkipped() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: now)
        let target = drawer("target content")
        try await store.addDrawer(target, now: now)
        let lineage = try #require(try await row(storage, target.id)["lineageID"])
        let sibling = drawer("restricted sibling content")
        try await store.addDrawer(sibling, now: now)
        try await overwrite(storage, sibling.id, [
            "lineageID": lineage,
            "adjectiveBitmap": .bitmap(Int64(AdjectiveSensitivity.restricted.rawValue) << 6),
        ])
        let siblingBefore = try await row(storage, sibling.id)

        let outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                   reason: "cascade", now: now,
                                                   sensitivityCeiling: .elevated)

        #expect(outcome.scrubbedIDs == [target.id], "the target is tombstoned")
        #expect(outcome.skippedAboveUnlock == 1, "the sibling is counted")
        #expect(outcome.refusedSiblingIDs.isEmpty, "a skipped sibling is never named")
        #expect(try await row(storage, target.id)["content"] == .text(""), "the target's content is zeroed")
        #expect(try await row(storage, sibling.id).values == siblingBefore.values, "the sibling is byte-identical")
    }

    /// The unlock check runs before S-3: an accepted target above the unlock is
    /// skipped and counted, never refused with the S-3 discipline violation,
    /// so the reply reveals nothing about the acceptance history of a record the
    /// caller cannot read.
    @Test("an accepted target above the unlock is skipped, not refused for S-3")
    func unlockIsCheckedBeforeS3() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: now)
        let target = drawer("accepted restricted content")
        try await store.addDrawer(target, now: now)
        let acceptedRestricted = Int64(State.accepted.rawValue)
            | (Int64(AdjectiveSensitivity.restricted.rawValue) << 6)
        try await overwrite(storage, target.id, ["adjectiveBitmap": .bitmap(acceptedRestricted)])

        let outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                   reason: "order", now: now,
                                                   sensitivityCeiling: .elevated)
        #expect(outcome.skippedAboveUnlock == 1)
        #expect(outcome.scrubbedIDs.isEmpty)
        do {
            try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                         reason: "order", now: now, sensitivityCeiling: .secret)
            Issue.record("within the unlock, S-3 must refuse the accepted target")
        } catch LocusKitError.disciplineViolation(_, _, let reason) {
            #expect(reason == DrawerStore.everAcceptedExpungeRefusal)
        }
    }
}
