// SensitivityCeilingTests.swift
//
// Security-boundary tests for the write verbs' sensitivity rule.
//
//   P1 — the tombstone (expunge) of a .restricted target under the default
//        .elevated unlock is skipped and counted, never a not-found error
//        (LOCUSKIT_SPEC § B-8c, Bob 2026-10-13). The row survives unchanged;
//        a caller unlocked to .restricted tombstones it.
//   P2 — retireKGFact refuses a fact whose own adjectiveSensitivity is
//        .restricted (inherited from its .restricted source drawer via
//        captureKGFact's adjective-bitmap copy) with the absent-fact error.
//        The fact must survive active after the refusal.
//   P3 — a .restricted lineage sibling of a .normal target is skipped and
//        counted, never named, while the target is tombstoned.

import Testing
import Foundation
import LocusKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite("Sensitivity ceiling — write verbs and the tombstone's unlock")
struct SensitivityCeilingTests {

    // MARK: - Scaffolding

    /// Open a single LocusKit estate registered with GeniusLocusKit. KGFact
    /// operations are wired lazily by ensureKGStore on first use.
    private func openOneEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-sensitivity-ceiling-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: testNow)
        let handle = try await kit.open(storage: storage, owner: owner, now: testNow)
        return (kit, handle)
    }

    /// Fixed timestamp shared across tests — 2026-01-01T00:00:00Z.
    private var testNow: Date { Date(timeIntervalSince1970: 1_735_689_600) }

    // MARK: - P1: the tombstone skips a .restricted target and counts it

    /// The verb passes the frame's unlock (default .elevated) to the storage
    /// tombstone, which reads the target's tier, read up, inside its own
    /// transaction. A .restricted target is above it: the verb returns zero
    /// tombstoned and one skipped, with no error, and the row survives. A
    /// genuinely absent id still throws.
    @Test
    func expungeSkipsRestrictedTargetAboveTheUnlockAndCountsIt() async throws {
        let (kit, handle) = try await openOneEstate()

        var frame = CaptureFrame(
            content: "restricted drawer that must not be tombstoned by an .elevated caller",
            channel: .typed,
            room: "ceiling-tests",
            latticeAnchor: .udc("000"),
            addedBy: "sensitivity-ceiling-tests",
            embeddingModelID: "test-model-v1"
        )
        frame.sensitivity = .restricted
        let drawer = try await kit.capture(handle, frame, now: testNow)

        await #expect(throws: (any Error).self, "a genuinely absent row must still throw") {
            _ = try await kit.expunge(
                handle, ExpungeFrame(rowID: UUID().uuidString, reason: "absent-row-probe", confirmation: true),
                now: testNow)
        }

        let outcome = try await kit.expunge(
            handle, ExpungeFrame(rowID: drawer.id, reason: "ceiling-probe", confirmation: true),
            now: testNow)
        #expect(outcome == ExpungeVerbOutcome(refusedSiblingIDs: [], skippedAboveUnlock: 1,
                                               skippedNotExportable: 0, tombstonedCount: 0),
                "zero tombstoned and one skipped; got \(outcome)")

        let estate = try await kit.estate(for: handle)
        let rowAfter = try await estate.allDrawers().first { $0.id == drawer.id }
        #expect(rowAfter != nil, "the .restricted drawer must still exist after the skip")
        #expect(rowAfter?.state != .tombstoned,
                "state must remain active, not tombstoned; got \(String(describing: rowAfter?.state))")
        #expect(rowAfter?.content == drawer.content, "content must be byte-identical to what was captured")

        // A caller unlocked to .restricted can read the row, so it tombstones it.
        let unlocked = try await kit.expunge(
            handle, ExpungeFrame(rowID: drawer.id, reason: "unlocked caller", confirmation: true,
                                 sensitivityCeiling: .restricted),
            now: testNow.addingTimeInterval(1))
        #expect(unlocked.tombstonedCount == 1)
        #expect(unlocked.skippedAboveUnlock == 0)
    }

    // MARK: - P2: retireKGFact refuses a fact with .restricted adjectiveSensitivity

    /// retireKGFact must refuse a fact whose adjectiveSensitivity is .restricted
    /// with the same error a genuinely missing fact produces. The adjectiveSensitivity
    /// is inherited from the source drawer: captureKGFact copies the source drawer's
    /// adjectiveBitmap onto the fact (the inheritance path the production check relies
    /// on). No existence oracle is provided to the caller. The fact must remain active
    /// in storage after the refusal.
    @Test
    func retireKGFactRefusesRestrictedSourceFactWithAbsentRowError() async throws {
        let (kit, handle) = try await openOneEstate()

        // Seed a .restricted source drawer so the KGFact inherits its
        // sensitivity via captureKGFact's adjective-bitmap inheritance path.
        var sourceFrame = CaptureFrame(
            content: "restricted source drawer for kg fact ceiling test",
            channel: .typed,
            room: "ceiling-tests",
            latticeAnchor: .udc("000"),
            addedBy: "sensitivity-ceiling-tests",
            embeddingModelID: "test-model-v1"
        )
        sourceFrame.sensitivity = .restricted
        let sourceDrawer = try await kit.capture(handle, sourceFrame, now: testNow)

        let fact = try await kit.captureKGFact(
            handle,
            subject: "RestrictedEntity",
            predicate: "hasProperty",
            object: "SensitiveValue",
            sourceDrawerID: sourceDrawer.id,
            now: testNow
        )

        // Pin the inheritance: captureKGFact copies the source drawer's
        // adjectiveBitmap. The production ceiling check reads the fact's OWN
        // adjectiveSensitivity. If this assertion fails, the inheritance path
        // has changed and the test is no longer exercising the ceiling check
        // for the intended reason.
        #expect(
            fact.adjectiveSensitivity == .restricted,
            "the fact must inherit .restricted adjectiveSensitivity from its source drawer"
        )

        // Observe the absent-fact error from a fact that genuinely does not exist.
        let absentFactID = UUID().uuidString
        var absentErrorRaw: Error?
        do {
            try await kit.retireKGFact(
                handle,
                rowID: absentFactID,
                changedBy: "sensitivity-ceiling-tests",
                now: testNow
            )
        } catch {
            absentErrorRaw = error
        }
        let absentError = try #require(absentErrorRaw, "a genuinely absent fact must produce an error")

        // Observe the ceiling error for the .restricted fact.
        var ceilingErrorRaw: Error?
        do {
            try await kit.retireKGFact(
                handle,
                rowID: fact.id,
                changedBy: "sensitivity-ceiling-tests",
                now: testNow
            )
        } catch {
            ceilingErrorRaw = error
        }
        let ceilingError = try #require(ceilingErrorRaw, "retireKGFact must throw for a .restricted fact")

        // Normalize: replace the absent fact id with the restricted fact id.
        // Both paths go through remap; the only difference is the id embedded
        // in the reason. This assertion goes red if the two paths ever diverge.
        let normalizedAbsent = String(describing: absentError)
            .replacingOccurrences(of: absentFactID, with: fact.id)
        let ceilingStr = String(describing: ceilingError)
        #expect(
            normalizedAbsent == ceilingStr,
            "ceiling error must match absent-fact error; absent='\(normalizedAbsent)' ceiling='\(ceilingStr)'"
        )

        // The fact must survive: still active, not withdrawn.
        let estate = try await kit.estate(for: handle)
        let allFacts = try await estate.allKGFactsIncludingRetired()
        let factAfter = allFacts.first { $0.id == fact.id }
        #expect(factAfter != nil, "the .restricted fact must still exist after the refused retire")
        #expect(
            factAfter?.state == .active,
            "state must remain .active, not .withdrawn; got \(String(describing: factAfter?.state))"
        )
    }

    // MARK: - P3: sibling above ceiling survives byte-identical through the lineage cascade

    /// The GLK tombstone verb passes the frame's unlock (default .elevated) to
    /// the lineage cascade. A sibling whose tier exceeds it is skipped: left
    /// byte-identical (content verbatim, state unchanged, both bitmaps
    /// unchanged, tombstonedAt nil) and counted in skippedAboveUnlock, never
    /// named (LOCUSKIT_SPEC § B-8c). The target, within the unlock, is
    /// tombstoned normally.
    ///
    /// Two fixture values pinned so a reader can see which branch runs:
    ///   Target  id: targetID   tier: .normal  (raw 0 ≤ ceiling raw 16 — admitted)
    ///   Sibling id: siblingID  tier: .restricted (raw 32 > unlock raw 16 — skipped)
    @Test
    func expungeSiblingAboveTheUnlockIsSkippedByteIdentical() async throws {
        let (kit, handle) = try await openOneEstate()

        // Seed the target: a .normal drawer (raw 0), within the .elevated
        // unlock (raw 16).
        let targetFrame = CaptureFrame(
            content: "normal-tier target that the erase verb admits — raw sensitivity 0",
            channel: .typed,
            room: "ceiling-sibling-tests",
            latticeAnchor: .udc("001"),
            addedBy: "sensitivity-ceiling-tests",
            embeddingModelID: "test-model-v1"
        )
        let targetDrawer = try await kit.capture(handle, targetFrame, now: testNow)
        let targetID = targetDrawer.id

        // Seed the sibling: a .restricted drawer in the SAME lineage.
        // Sensitivity raw 32 > ceiling raw 16, so the cascade must refuse it
        // and leave it byte-identical. The lineageID ties it to the target.
        var siblingFrame = CaptureFrame(
            content: "restricted-tier sibling that must survive the cascade byte-identical — raw sensitivity 32",
            channel: .typed,
            room: "ceiling-sibling-tests",
            latticeAnchor: .udc("002"),
            addedBy: "sensitivity-ceiling-tests",
            embeddingModelID: "test-model-v1"
        )
        siblingFrame.sensitivity = .restricted
        siblingFrame.lineageID = targetDrawer.lineageID
        let siblingDrawer = try await kit.capture(handle, siblingFrame, now: testNow.addingTimeInterval(1))
        let siblingID = siblingDrawer.id

        // Snapshot the sibling's bitmaps before the erase so we can
        // prove byte-identity after (matching the assertion model in
        // LocusKitTests/ExpungeTests+S3SiblingRefusal.swift `s3RefusedAcceptedSiblingLeftIntact`).
        let sibContentBefore = siblingDrawer.content
        let sibAdjBefore = siblingDrawer.adjectiveBitmap
        let sibOpBefore = siblingDrawer.operationalBitmap

        // Call the GLK erase verb on the .normal target. The verb must
        // succeed for the target and refuse the .restricted sibling.
        let outcome = try await kit.expunge(
            handle,
            ExpungeFrame(rowID: targetID, reason: "ceiling-sibling-probe", confirmation: true),
            now: testNow
        )

        let estate = try await kit.estate(for: handle)
        let allAfter = try await estate.allDrawers()

        // The .normal target must be tombstoned.
        let targetAfter = allAfter.first { $0.id == targetID }
        #expect(targetAfter?.state == .tombstoned,
                "the .normal target (raw 0 ≤ ceiling raw 16) must be tombstoned after expunge")

        // The .restricted sibling must survive byte-identical.
        let sibAfter = allAfter.first { $0.id == siblingID }
        #expect(sibAfter != nil,
                "the .restricted sibling (\(siblingID)) must still exist after the expunge")
        #expect(
            sibAfter?.content == sibContentBefore,
            "sibling content must be byte-identical; got '\(sibAfter?.content ?? "<nil>")'"
        )
        #expect(
            sibAfter?.adjectiveBitmap == sibAdjBefore,
            "sibling adjectiveBitmap must be unchanged (ceiling refusal is write-free)"
        )
        #expect(
            sibAfter?.operationalBitmap == sibOpBefore,
            "sibling operationalBitmap must be unchanged (ceiling refusal is write-free)"
        )
        #expect(
            sibAfter?.tombstonedAt == nil,
            "sibling tombstonedAt must remain nil — it was not erased"
        )

        // The sibling is counted, never named, so the partial tombstone is
        // detectable to the caller (SPEC B-8b, MXE-FA; LOCUSKIT_SPEC § B-8c).
        #expect(outcome.skippedAboveUnlock == 1, "the .restricted sibling is counted; got \(outcome)")
        #expect(!outcome.refusedSiblingIDs.contains(siblingID),
                "a skipped sibling is never named; got \(outcome.refusedSiblingIDs)")
        #expect(outcome.tombstonedCount == 1, "the target is tombstoned")
    }
}
