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
    // MARK: - withdraw

    /// Withdraw a drawer — move its `State` axis to `.withdrawn`.
    ///
    /// Delegates to `DrawerStore.mutateState(.withdrawn, via: .retract)`,
    /// which composes the new adjective bitmap by clearing the 6-bit
    /// state slot (bits 0–5, mask `0x3F`) and OR-ing in
    /// `State.withdrawn.rawValue`, preserving the upper adjective axes
    /// (sensitivity / exportability / trust). The projection update and
    /// the sealed `AuditEvent` are appended atomically — there is no
    /// observable window in which the state flip exists without its
    /// audit event.
    ///
    /// - Parameters:
    ///   - rowID: the drawer's `id`.
    ///   - reason: optional free-text justification, written verbatim
    ///     into the audit row's `reason` column.
    ///   - now: the instant the verb stamps on the state write, its audit
    ///     event and the Merkle rollup.
    func withdraw(rowID: RowID, reason: String? = nil, now: Date) async throws {
        guard let drawer = try await store.getDrawer(id: rowID) else {
            throw LocusKitError.drawerNotFound(id: rowID)
        }
        // Withdrawal is a STATE transition (active/pending/contested/…
        // → withdrawn via `retract`), so it MUST go through mutateState,
        // which validates the transition against the automaton. Field edits
        // cannot move state: the write gate forbids it, so this is the only route.
        let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
        try await store.mutateState(
            drawerId: rowID,
            to: .withdrawn,
            via: .retract,
            changedBy: changedBy.isEmpty ? "estate" : changedBy,
            reason: reason ?? "withdrawn via Estate.withdraw",
            now: now
        )
        // NT-L3: Merkle rollup after state change, from the drawer's
        // container (its chest, or the room holding it directly; ADR-027 D1).
        if let container = UUID(uuidString: drawer.parentNodeId) {
            try await rollupMerkleRoots(containerNodeId: container, now: now)
        }
    }
}
