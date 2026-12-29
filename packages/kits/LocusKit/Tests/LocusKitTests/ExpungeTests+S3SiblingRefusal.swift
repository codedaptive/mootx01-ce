import Foundation
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

extension ExpungeTests {

    // MARK: - S-3 refusal preserves the sibling row

    static let idAcceptedSibling = "33333333-3333-4333-8333-333333333333"
    static let idLineageHead     = "44444444-4444-4444-8444-444444444444"

    /// Build a lineage containing one ACCEPTED (audit-grade) row and one
    /// active head: D1 is captured with trust=canonical (raw 3 at bits
    /// 18-23, satisfying S-1), promoted to accepted, then D2 is added
    /// with the same lineageID. An accepted row is not an active
    /// predecessor, so adding D2 does NOT supersede D1.
    private func makeAcceptedSiblingLineage(
        _ store: DrawerStore
    ) async throws {
        let lineage = UUID()
        let d1 = Drawer(
            id: Self.idAcceptedSibling,
            content: "accepted-audit-grade-content",
            parentNodeId: "test-parent",
            addedBy: "test",
            filedAt: t(1_700_000_000),
            embeddingModelID: "minilm-v6",
            adjectiveBitmap: 3 << 18,
            operationalBitmap: 0,
            lineageID: lineage
        )
        try await store.addDrawer(d1, now: TestInstant.now)
        try await store.mutateState(
            drawerId: Self.idAcceptedSibling,
            to: .accepted,
            via: .promote,
            changedBy: "test",
            now: t(1_700_000_100)
        )
        let d2 = Drawer(
            id: Self.idLineageHead,
            content: "head-content",
            parentNodeId: "test-parent",
            addedBy: "test",
            filedAt: t(1_700_000_200),
            embeddingModelID: "minilm-v6",
            adjectiveBitmap: 0,
            operationalBitmap: 0,
            lineageID: lineage
        )
        try await store.addDrawer(d2, now: TestInstant.now)
    }

    /// When S-3 refuses an accepted sibling (a drawer that was ever accepted is
    /// never expunged), the sibling stays byte-identical: content, state, bitmaps,
    /// tombstonedAt, and audit trail. The refusal branch writes nothing.
    @Test("expungeGated: S-3-refused accepted sibling is left byte-identical")
    func s3RefusedAcceptedSiblingLeftIntact() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        try await makeAcceptedSiblingLineage(store)

        let before = try await store.getDrawer(id: Self.idAcceptedSibling)
        #expect(before?.state == .accepted)
        #expect(before?.content == "accepted-audit-grade-content")
        let auditBefore = try await auditEventCount(store, Self.idAcceptedSibling)
        #expect(auditBefore == 2)  // capture + promote

        try await store.expungeGated(
            drawerId: Self.idLineageHead,
            changedBy: "test",
            reason: "MXE-EZ regression",
            now: t(1_700_000_300)
        )

        // The head itself is scrubbed and tombstoned as before.
        let headAfter = try await store.getDrawer(id: Self.idLineageHead)
        #expect(headAfter?.state == .tombstoned)
        #expect(headAfter?.content == "")

        // The refused sibling is byte-identical: content verbatim (this
        // also proves it was NOT recorded in the erasure ledger — the
        // ErasureOverlay nulls content at read time for ledgered ids),
        // state, both bitmaps, no tombstone stamp, no new audit event.
        let after = try await store.getDrawer(id: Self.idAcceptedSibling)
        #expect(after?.content == "accepted-audit-grade-content",
                "refused sibling content must survive verbatim")
        #expect(after?.state == .accepted)
        #expect(after?.adjectiveBitmap == before?.adjectiveBitmap)
        #expect(after?.operationalBitmap == before?.operationalBitmap)
        #expect(after?.tombstonedAt == nil)
        let auditAfter = try await auditEventCount(store, Self.idAcceptedSibling)
        #expect(auditAfter == auditBefore,
                "no audit event may be appended for a refused sibling")
    }

    /// The caller can tell the expunge was partial: the outcome carries
    /// the refused sibling ids in walk order.
    @Test("expungeGated: outcome reports refused siblings — partial expunge is detectable")
    func expungeOutcomeReportsRefusedSiblings() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        try await makeAcceptedSiblingLineage(store)

        let outcome = try await store.expungeGated(
            drawerId: Self.idLineageHead,
            changedBy: "test",
            reason: "partial-detection test",
            now: t(1_700_000_300)
        )
        #expect(outcome.refusedSiblingIDs == [Self.idAcceptedSibling],
                "the refused accepted sibling must be reported to the caller")
        // sealAudit defaulted to true, so the event was sealed in the
        // transaction and is not carried in the outcome.
        #expect(outcome.auditEvent == nil)
    }
}
