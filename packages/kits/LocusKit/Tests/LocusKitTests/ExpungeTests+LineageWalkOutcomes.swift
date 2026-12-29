import Foundation
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

extension ExpungeTests {

    /// A lineage with no accepted members: every member is scrubbed and
    /// tombstoned, and the outcome reports zero refusals.
    @Test("expungeGated: lineage with no accepted members scrubs all and reports zero refusals")
    func expungeOutcomeEmptyForCleanLineage() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)

        let lineage = UUID()
        let predecessorId = "55555555-5555-4555-8555-555555555555"
        let headId = "66666666-6666-4666-8666-666666666666"
        try await store.addDrawer(Drawer(
            id: predecessorId,
            content: "predecessor-content",
            parentNodeId: "test-parent",
            addedBy: "test",
            filedAt: t(1_700_000_000),
            embeddingModelID: "minilm-v6",
            adjectiveBitmap: 0,
            operationalBitmap: 0,
            lineageID: lineage
        ), now: TestInstant.now)
        try await store.addDrawer(Drawer(
            id: headId,
            content: "head-content",
            parentNodeId: "test-parent",
            addedBy: "test",
            filedAt: t(1_700_000_100),
            embeddingModelID: "minilm-v6",
            adjectiveBitmap: 0,
            operationalBitmap: 0,
            lineageID: lineage
        ), now: TestInstant.now)

        let outcome = try await store.expungeGated(
            drawerId: headId,
            changedBy: "test",
            reason: "clean-lineage test",
            now: t(1_700_000_200)
        )
        #expect(outcome.refusedSiblingIDs.isEmpty,
                "no refusals in a lineage without accepted members")

        // Gate-admitted members are still scrubbed and tombstoned as before.
        let predecessorAfter = try await store.getDrawer(id: predecessorId)
        #expect(predecessorAfter?.state == .tombstoned)
        #expect(predecessorAfter?.content == "")
        let headAfter = try await store.getDrawer(id: headId)
        #expect(headAfter?.state == .tombstoned)
        #expect(headAfter?.content == "")
    }

    /// Attack case, end to end: lineage membership is selected solely by
    /// matching lineageID, and a capture accepts a caller-supplied lineageID
    /// (VaultKit maps a vault note's frontmatter `moot_id` straight into
    /// `CaptureFrame.lineageID`). An attacker can create a row inside a protected
    /// accepted row's lineage and expunge it, walking the shared lineage. The
    /// accepted row must survive that walk byte-identical.
    @Test("reachability: capturing into an accepted row's lineage and expunging does not touch the accepted row")
    func attackerLineageJoinCannotScrubAcceptedRow() async throws {
        let (estate, url) = try await makeEstate()

        // The protected row: captured and promoted to accepted
        // legitimately (trust=canonical at bits 18-23 satisfies S-1).
        let lineage = UUID()
        let protectedId = "77777777-7777-4777-8777-777777777777"
        try await estate.store.addDrawer(Drawer(
            id: protectedId,
            content: "protected-audit-grade-content",
            parentNodeId: "test-parent",
            addedBy: "owner",
            filedAt: t(1_700_000_000),
            embeddingModelID: "minilm-v6",
            adjectiveBitmap: 3 << 18,
            operationalBitmap: 0,
            lineageID: lineage
        ), now: TestInstant.now)
        try await estate.store.mutateState(
            drawerId: protectedId,
            to: .accepted,
            via: .promote,
            changedBy: "owner",
            now: t(1_700_000_100)
        )
        let before = try await estate.store.getDrawer(id: protectedId)
        #expect(before?.state == .accepted)

        // The attacker's row: an ordinary capture that names the
        // protected row's lineageID — the moot_id path.
        let attackerFrame = CaptureFrame(
            content: "attacker-controlled note",
            channel: .typed,
            room: "test-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "attacker",
            embeddingModelID: "minilm-v6",
            lineageID: lineage
        )
        let attackerRow = try await estate.capture(attackerFrame, now: t(1_700_000_000))

        // Expunging the attacker's own row walks the shared lineage.
        // The Estate wrapper must report the refusal — an expunge that
        // refused a sibling is not a success (LOCUSKIT_SPEC § B-8b).
        let outcome = try await estate.expunge(
            rowID: attackerRow.id,
            reason: "attacker-initiated expunge",
            confirmation: true,
            now: TestInstant.now
        )
        #expect(outcome.refusedSiblingIDs == [protectedId],
                "Estate.expunge must surface the S-3-refused accepted sibling to its caller")

        // The attacker's row is gone…
        let attackerAfter = try await estate.store.getDrawer(id: attackerRow.id)
        #expect(attackerAfter?.state == .tombstoned)
        #expect(attackerAfter?.content == "")

        // …and the protected accepted row is byte-identical.
        let after = try await estate.store.getDrawer(id: protectedId)
        #expect(after?.content == "protected-audit-grade-content",
                "the protected accepted row must survive an attacker-initiated lineage expunge")
        #expect(after?.state == .accepted)
        #expect(after?.adjectiveBitmap == before?.adjectiveBitmap)
        #expect(after?.operationalBitmap == before?.operationalBitmap)
        #expect(after?.tombstonedAt == nil)
    }
}
