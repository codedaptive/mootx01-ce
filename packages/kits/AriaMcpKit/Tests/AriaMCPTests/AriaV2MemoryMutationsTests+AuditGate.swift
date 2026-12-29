// AriaV2MemoryMutationsTests+AuditGate.swift: erase and reject against the audit gate
// (accepted memories), and the skips counted for unlock and exportability.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP

extension AriaV2MemoryMutationsTests {
    /// Parity gate: moot_erase_memory content[0].text for the partial erase path.
    ///
    /// "Partially tombstoned memory; 1 sibling(s) kept: ever accepted, an id that is not a UUID, or refused by the audit gate."
    /// (AriaV2MemoryMutationConfirmation.eraseText)
    ///
    /// Setup: an accepted (audit-gate-blocked) ancestor D1 and an active sibling D2
    /// in the same lineage.  Tombstoning D2 yields tombstoned_partially with one refused sibling.
    @Test("partial erase envelope text matches Swift")
    func partialEraseEnvelopeTextMatchesSwift() async throws {
        let fixture = try await makeFixture()
        // D1: accepted (S-3 will refuse its tombstone).
        let d1 = try await fixture.kit.capture(fixture.handle, frame(content: "partial-erase-anchor"), now: fixtureCaptureInstant)
        try await fixture.kit.mutate(fixture.handle, MutateFrame(rowID: d1.id, kind: .correctTrust(.canonical)), now: fixtureCaptureInstant)
        try await fixture.kit.mutate(fixture.handle, MutateFrame(rowID: d1.id, kind: .accept), now: fixtureCaptureInstant)
        // D2: active sibling in the same lineage.
        var d2Frame = frame(content: "partial-erase-sibling")
        d2Frame.lineageID = d1.lineageID
        let d2 = try await fixture.kit.capture(fixture.handle, d2Frame, now: fixtureCaptureInstant)
        let d2ID = try #require(UUID(uuidString: d2.id))

        let result = try await fixture.service.erase(arguments: .object([
            "memory_id": .string(d2ID.uuidString), "confirmation": .bool(true),
        ]))
        // content[0].text: partial text with exactly 1 refused sibling.
        #expect(
            contentText(result) == "Partially tombstoned memory; 1 sibling(s) kept: ever accepted, an id that is not a UUID, or refused by the audit gate.",
            "moot_erase_memory partial content[0].text; got: \(String(describing: contentText(result)))"
        )
    }

    /// LOCUSKIT_SPEC § B-8c: the tombstone of a memory above
    /// the caller's unlock (the fixture's default `.elevated`) is skipped and
    /// counted, never a not-found refusal. A lone target skipped tombstones
    /// nothing: the reply is a success with outcome `nothing_tombstoned`,
    /// meta.tombstonedCount 0 and meta.skippedAboveUnlock 1, and the row
    /// survives.
    @Test("the tombstone of a memory above the caller's unlock is skipped and counted in meta")
    func tombstoneAboveTheUnlockIsSkippedAndCounted() async throws {
        let fixture = try await makeFixture()
        var restrictedFrame = frame(content: "restricted memory above the caller's unlock")
        restrictedFrame.sensitivity = .restricted
        let restricted = try await fixture.kit.capture(fixture.handle, restrictedFrame, now: fixtureCaptureInstant)
        let restrictedID = try #require(UUID(uuidString: restricted.id))

        let result = try await fixture.service.erase(arguments: .object([
            "memory_id": .string(restrictedID.uuidString), "confirmation": .bool(true),
        ]))
        #expect(result.objectValue?["isError"] == .bool(false), "a skip is not an error: \(result)")
        let meta = result.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue
        #expect(meta?["skippedAboveUnlock"] == .integer(1), "one record skipped: \(String(describing: meta))")
        #expect(meta?["tombstonedCount"] == .integer(0), "zero tombstoned: \(String(describing: meta))")
        #expect(meta?["skippedNotExportable"] == .integer(0))
        #expect(data(result)?["outcome"] == .string("nothing_tombstoned"), "a lone skipped target tombstones nothing")
        #expect(data(result)?["refused_sibling_memory_ids"] == .array([]), "a skipped record is never named")
        #expect(contentText(result)
            == "Tombstoned nothing for memory; 1 record(s) above the caller's unlock skipped.")
        let after = try #require(try await fixture.kit.getDrawers(in: fixture.handle, ids: [restricted.id],
                                                                  hydrationLevel: .structured).first)
        #expect(after.state != .tombstoned, "the row is untouched")
    }

    /// The K1 B erase refusal, in the exact text both ports return.
    private static let everAcceptedErase = "erase failed: this memory was accepted, and accepted memories are audit-grade: no agent confirmation can erase one, even after it is contested, superseded or withdrawn; only the estate owner can remove it; ask the owner rather than act for them"

    /// S-3 protects the row: the two-call route an agent had,
    /// contest, supersede or withdraw an accepted memory and then erase it
    /// with confirmation true, is refused with `gate_refused` naming the owner
    /// path, and the memory survives. Every step is an agent call except the
    /// acceptance.
    @Test("contest, supersede or withdraw then erase with an agent confirmation is refused")
    func eraseAfterLeavingAcceptedIsRefused() async throws {
        for exit in ["contest", "supersede", "withdraw"] {
            let fixture = try await makeFixture()
            let stored = try await fixture.kit.capture(fixture.handle, frame(content: "accepted then \(exit)"), now: fixtureCaptureInstant)
            try await fixture.kit.mutate(fixture.handle, MutateFrame(rowID: stored.id, kind: .correctTrust(.canonical)), now: fixtureCaptureInstant)
            try await fixture.kit.mutate(fixture.handle, MutateFrame(rowID: stored.id, kind: .accept), now: fixtureCaptureInstant)
            let memoryID = try #require(UUID(uuidString: stored.id)).uuidString
            let left = exit == "withdraw"
                ? try await fixture.service.withdraw(arguments: .object(["memory_id": .string(memoryID)]))
                : try await fixture.service.update(arguments: .object([
                    "memory_id": .string(memoryID), "mutation": .string(exit)]))
            #expect(left.objectValue?["isError"] != .bool(true), "\(exit): the exit is an agent call that succeeds")
            let erase = try await fixture.service.erase(arguments: .object([
                "memory_id": .string(memoryID), "confirmation": .bool(true)]))
            let error = erase.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
            #expect(error?["code"] == .string("gate_refused"), "\(exit)")
            #expect(error?["message"] == .string(Self.everAcceptedErase), "\(exit)")
            #expect(error?["retryable"] == .bool(false))
            #expect(contentText(erase) == Self.everAcceptedErase)
            let after = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: stored.id))
            #expect(after.tombstonedAt == nil && after.content == "accepted then \(exit)", "\(exit): the memory survives")
        }
    }

    /// The K1 B reject text reaches a v2 caller as gate_refused, with no
    /// contest in it.
    @Test("rejecting an accepted memory is gate_refused with the K1 B text")
    func rejectOfAcceptedIsGateRefused() async throws {
        let fixture = try await makeFixture()
        let stored = try await fixture.kit.capture(fixture.handle, frame(content: "accepted, then rejected"), now: fixtureCaptureInstant)
        try await fixture.kit.mutate(fixture.handle, MutateFrame(rowID: stored.id, kind: .correctTrust(.canonical)), now: fixtureCaptureInstant)
        try await fixture.kit.mutate(fixture.handle, MutateFrame(rowID: stored.id, kind: .accept), now: fixtureCaptureInstant)
        let memoryID = try #require(UUID(uuidString: stored.id)).uuidString
        let reject = try await fixture.service.update(arguments: .object([
            "memory_id": .string(memoryID), "mutation": .string("reject")]))
        let error = reject.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
        #expect(error?["code"] == .string("gate_refused"))
        #expect(error?["message"] == .string("reject failed: accepted memories are audit-grade and cannot be rejected or erased by an agent; supersede or withdraw it instead; only the estate owner can remove it; ask the owner rather than act for them"))
    }

    @Test("a memory that was never accepted still erases with an agent confirmation")
    func neverAcceptedEraseSucceeds() async throws {
        let fixture = try await makeFixture()
        let stored = try await fixture.kit.capture(fixture.handle, frame(content: "never accepted"), now: fixtureCaptureInstant)
        let memoryID = try #require(UUID(uuidString: stored.id)).uuidString
        _ = try await fixture.service.update(arguments: .object([
            "memory_id": .string(memoryID), "mutation": .string("contest")]))
        let erase = try await fixture.service.erase(arguments: .object([
            "memory_id": .string(memoryID), "confirmation": .bool(true)]))
        #expect(data(erase)?["outcome"] == .string("tombstoned"))
    }

    /// The exportable-only gate checks siblings too (LOCUSKIT_SPEC § B-8c):
    /// under an exportable-only caller, a private lineage sibling of a public
    /// target is skipped and counted in meta.skippedNotExportable, never named
    /// and never tombstoned, while the public target is tombstoned.
    @Test("exportable-only: a non-public sibling of a public target is skipped and counted, not named")
    func exportableOnlySkipsANonPublicSibling() async throws {
        let fixture = try await makeFixture(exportableOnly: true)
        var siblingFrame = frame(content: "private sibling the exportable-only caller cannot see")
        siblingFrame.exportability = .private_
        let sibling = try await fixture.kit.capture(fixture.handle, siblingFrame, now: fixtureCaptureInstant)
        var targetFrame = frame(content: "public target")
        targetFrame.lineageID = sibling.lineageID
        let target = try await fixture.kit.capture(fixture.handle, targetFrame, now: fixtureCaptureInstant)
        let targetID = try #require(UUID(uuidString: target.id))

        let result = try await fixture.service.erase(arguments: .object([
            "memory_id": .string(targetID.uuidString), "confirmation": .bool(true),
        ]))
        #expect(result.objectValue?["isError"] == .bool(false), "\(result)")
        let meta = result.objectValue?["structuredContent"]?.objectValue?["meta"]?.objectValue
        #expect(meta?["skippedNotExportable"] == .integer(1), "the sibling is counted: \(String(describing: meta))")
        #expect(meta?["skippedAboveUnlock"] == .integer(0))
        #expect(meta?["tombstonedCount"] == .integer(1), "only the target is tombstoned")
        #expect(data(result)?["outcome"] == .string("tombstoned_partially"))
        #expect(data(result)?["refused_sibling_memory_ids"] == .array([]), "the sibling is never named")
        #expect(contentText(result)
            == "Partially tombstoned memory; 1 record(s) that are not public skipped.")
        let after = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: sibling.id))
        #expect(after.tombstonedAt == nil && after.content == "private sibling the exportable-only caller cannot see",
                "the private sibling is left byte-identical")
        let gone = try #require(try await fixture.kit.drawerById(in: fixture.handle, rowID: target.id))
        #expect(gone.tombstonedAt != nil, "the public target is tombstoned")
    }
}
