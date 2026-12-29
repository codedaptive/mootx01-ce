// TombstoneCeilingTests+ExportableOnly.swift
// Tests for DrawerStore.expungeGated under the exportable-only posture: non-public targets and siblings
// are skipped and counted in skippedNotExportable.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

extension TombstoneCeilingTests {

    /// Exportability bits 12-17 at public (32), the cookbook §2.3 slot.
    private static let publicExportability = Int64(AdjectiveExportability.public_.rawValue) << 12

    /// The exportable-only posture is part of the unlock (§ B-8c): a private
    /// lineage sibling of a public target is skipped and counted in
    /// `skippedNotExportable`, never named, and left byte-identical, while the
    /// target is tombstoned. Without the posture the same sibling is
    /// tombstoned.
    @Test("exportable-only: a non-public sibling of a public target is skipped and counted")
    func nonPublicSiblingIsSkippedUnderExportableOnly() async throws {
        for exportableOnly in [true, false] {
            let url = TestStorage.tempURL()
            let storage = TestStorage.sqlite(url)
            let store = try await DrawerStore(storage: storage, now: now)
            let target = drawer("public target content", adjective: Self.publicExportability)
            try await store.addDrawer(target, now: now)
            let lineage = try #require(try await row(storage, target.id)["lineageID"])
            let sibling = drawer("private sibling content")
            try await store.addDrawer(sibling, now: now)
            try await overwrite(storage, sibling.id, ["lineageID": lineage])
            let siblingBefore = try await row(storage, sibling.id)

            let outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                       reason: "exportable-only cascade", now: now,
                                                       exportableOnly: exportableOnly)

            #expect(outcome.refusedSiblingIDs.isEmpty, "a skipped sibling is never named")
            #expect(outcome.skippedAboveUnlock == 0)
            #expect(try await row(storage, target.id)["content"] == .text(""), "the target is tombstoned")
            if exportableOnly {
                #expect(outcome.scrubbedIDs == [target.id], "only the target is tombstoned")
                #expect(outcome.skippedNotExportable == 1, "the private sibling is counted")
                #expect(try await row(storage, sibling.id).values == siblingBefore.values,
                        "the private sibling is byte-identical")
            } else {
                #expect(outcome.scrubbedIDs == [target.id, sibling.id], "without the posture the sibling goes too")
                #expect(outcome.skippedNotExportable == 0)
            }
        }
    }

    /// The exportable-only skip runs before the S-3 refusal and fails closed
    /// on an off-scale exportability raw: under the posture, an ever-accepted
    /// private sibling is counted in `skippedNotExportable`, never named in
    /// `refusedSiblingIDs`, and a sibling at the off-scale raw 40 (bits 12-17)
    /// is skipped as not public.
    @Test("exportable-only: an ever-accepted private sibling is counted, not named; an off-scale raw is not public")
    func exportableOnlySkipPrecedesS3AndFailsClosed() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: now)
        let target = drawer("public target content", adjective: Self.publicExportability)
        try await store.addDrawer(target, now: now)
        let lineage = try #require(try await row(storage, target.id)["lineageID"])
        let accepted = drawer("ever-accepted private sibling")
        try await store.addDrawer(accepted, now: now)
        try await overwrite(storage, accepted.id, [
            "lineageID": lineage, "adjectiveBitmap": .bitmap(Int64(State.accepted.rawValue)),
        ])
        let offScale = drawer("off-scale exportability sibling")
        try await store.addDrawer(offScale, now: now)
        try await overwrite(storage, offScale.id, ["lineageID": lineage, "adjectiveBitmap": .bitmap(40 << 12)])
        let acceptedBefore = try await row(storage, accepted.id)
        let offScaleBefore = try await row(storage, offScale.id)

        let outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                   reason: "exportable-only order", now: now,
                                                   exportableOnly: true)

        #expect(outcome.refusedSiblingIDs.isEmpty, "a skipped sibling is never named, even when ever accepted")
        #expect(outcome.skippedNotExportable == 2)
        #expect(outcome.scrubbedIDs == [target.id])
        #expect(try await row(storage, accepted.id).values == acceptedBefore.values)
        #expect(try await row(storage, offScale.id).values == offScaleBefore.values)
    }

    /// A private target under the exportable-only posture is skipped inside
    /// the transaction: nothing written, `skippedNotExportable` 1, no event.
    @Test("exportable-only: a non-public target is skipped and counted, nothing written")
    func nonPublicTargetIsSkippedUnderExportableOnly() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let store = try await DrawerStore(storage: storage, now: now)
        let target = drawer("private target content")
        try await store.addDrawer(target, now: now)
        let before = try await row(storage, target.id)

        let outcome = try await store.expungeGated(drawerId: target.id, changedBy: "test-agent",
                                                   reason: "exportable-only target", now: now,
                                                   sealAudit: false, exportableOnly: true)

        #expect(outcome.skippedNotExportable == 1)
        #expect(outcome.skippedAboveUnlock == 0)
        #expect(outcome.scrubbedIDs.isEmpty)
        #expect(outcome.auditEvent == nil)
        #expect(try await row(storage, target.id).values == before.values, "left byte-identical")
    }
}
