import EngramLib
import Foundation
import IntellectusLib
import PersistenceKit
import SubstrateML
import SubstrateKernel
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
// Substrate primitives are conformance-gated across both ports; a local copy drifts.
// See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateLib
import SubstrateTypes

public extension Estate {
    // MARK: - Archive (community review duplicate resolution)

    /// Archive a drawer by running the full expunge path (tombstones the row,
    /// zeroes the content blob, records an erasure ledger entry, seals the
    /// audit event). This is the estate effect that backs the community review
    /// "archive the older duplicate" resolution choices.
    ///
    /// Semantics:
    ///   - The drawer becomes invisible to any consumer that filters on
    ///     `tombstonedAt == nil` (review sessions, recall, LAN eligibility).
    ///   - The row is retained in the database with tombstonedAt stamped, so
    ///     the erasure ledger and audit trail remain intact.
    ///   - Content is zeroed to prevent retention of archived duplicates.
    ///
    /// Throws `LocusKitError.drawerNotFound` if the id does not resolve,
    /// `LocusKitError.disciplineViolation` with reason
    /// `DrawerStore.everAcceptedExpungeRefusal` if the drawer was ever accepted
    /// (S-3 protects the row), or `LocusKitError.invalidContent` if the gate
    /// refuses the transition for another reason.
    ///
    /// The `DrawerStore.ExpungeOutcome.refusedSiblingIDs` field names any
    /// lineage siblings refused (S-3, an id that is not a UUID, or the gate on
    /// a corrupt row). The unlock is the default `.secret`, so nothing is
    /// skipped on this path. The caller receives the full outcome
    /// so it can propagate partial refusals accurately rather than treating
    /// a partial expunge as a complete success (SPEC B-8b).
    func archiveDrawer(
        id: String,
        reason: String,
        now: Date
    ) async throws -> DrawerStore.ExpungeOutcome {
        // Delegate to `expunge`: confirmation is always true
        // because the community review coordinator is the decision authority —
        // the caller has already confirmed via the choiceID it submitted.
        try await expunge(rowID: id, reason: reason, confirmation: true, now: now)
    }
}
