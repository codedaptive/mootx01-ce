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
    /// Expunge a drawer and return the full outcome with the unsealed audit
    /// event for deferred sealing.
    ///
    /// This is the GeniusLocusKit-exclusive entry point for the two-step §B-2a
    /// expunge orchestration: GLK calls this (step 1), performs its cross-kit
    /// vector/corpus delete (step 2), then seals via `sealExpungeAudit(_:)` or
    /// `sealExpungeOrphanAudit(rowID:successEvent:now:)` (step 3). The
    /// outcome's `auditEvent` is non-nil whenever the target was tombstoned
    /// (`scrubbedIDs` non-empty); it is nil only when the target was skipped
    /// (above the caller's unlock, or not public under `exportableOnly`), in
    /// which case nothing was written and
    /// there is nothing to seal. A nil event beside a non-empty `scrubbedIDs`
    /// is an internal contract violation — GLK traps it with a force-unwrap.
    ///
    /// `skippedAboveUnlock` counts records whose tier, read up, exceeds
    /// `sensitivityCeiling`, the caller's unlock (LOCUSKIT_SPEC § B-8c);
    /// `skippedNotExportable` counts records skipped as not public under
    /// `exportableOnly`. `refusedSiblingIDs` names every lineage member within the unlock not
    /// tombstoned: S-3-refused (rows that were ever accepted), id-refused (an
    /// id that is not a UUID) or gate-refused (a corrupt row only);
    /// `scrubbedIDs` names the target and every sibling scrubbed, the set GLK
    /// scopes its cross-kit delete to. Invariant (SPEC B-8b): an expunge that
    /// refused a sibling is not a success, and a layer that summarises it as
    /// one is the defect — GLK must scope its cross-kit vector delete to the
    /// members that were actually scrubbed and must report the refusal to its
    /// own callers.
    ///
    /// Separating this path from `expunge()` keeps arbitrary callers from suppressing the audit event.
    func expungeReturningUnsealedEvent(
        rowID: RowID,
        reason: String,
        confirmation: Bool,
        sensitivityCeiling: AdjectiveSensitivity = .secret,
        exportableOnly: Bool = false,
        now: Date
    ) async throws -> DrawerStore.ExpungeOutcome {
        guard confirmation else {
            throw LocusKitError.invalidContent(
                "expunge requires confirmation: true (destructive op)"
            )
        }
        guard let drawer = try await store.getDrawer(id: rowID) else {
            throw LocusKitError.drawerNotFound(id: rowID)
        }
        let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""

        let outcome = try await store.expungeGated(
            drawerId: rowID,
            changedBy: changedBy.isEmpty ? "estate" : changedBy,
            reason: reason.isEmpty ? "expunged via Estate.expunge" : reason,
            now: now,
            sealAudit: false,
            sensitivityCeiling: sensitivityCeiling,
            exportableOnly: exportableOnly
        )
        try await rollupScrubbedContainers(outcome, target: drawer, now: now)
        // Invariant (SPEC B-8b): the whole outcome flows up —
        // unsealed event AND refusedSiblingIDs — so GLK can scope its
        // cross-kit vector delete to the scrubbed members and report a
        // partial expunge as partial. See expunge() in Estate+expunge.swift.
        return outcome
    }

    /// Return all drawer ids sharing the same lineage as `rowID`.
    ///
    /// GLK's erase verb reads it before the expunge, to snapshot each
    /// member's content for the wing-lexicon fold. The set the expunge
    /// actually scrubbed is `ExpungeOutcome.scrubbedIDs`, never a second
    /// read of this chain.
    func lineageChain(for rowID: RowID) async throws -> [String] {
        try await store.lineageChain(for: rowID)
    }

    /// The Merkle rollup after an expunge. Rolls up every container
    /// that holds a member the expunge scrubbed — not just the initiating
    /// drawer's — so a cross-room lineage expunge keeps every affected room's
    /// root correct (lineage members can migrate via reanchor). The
    /// members are the outcome's `scrubbedIDs`, which the expunge read inside
    /// its own transaction (LOCUSKIT_SPEC § 5 B-8b); a tombstoned row keeps its
    /// `parentNodeId`, so each container is read after the expunge. The
    /// target's container, read before it, is included whenever the target
    /// was scrubbed.
    internal func rollupScrubbedContainers(
        _ outcome: DrawerStore.ExpungeOutcome, target: Drawer, now: Date
    ) async throws {
        // A target skipped above the caller's unlock wrote nothing, so no
        // container's root moved.
        guard !outcome.scrubbedIDs.isEmpty else { return }
        let scrubbed = (try? await store.getDrawers(ids: outcome.scrubbedIDs)) ?? []
        let containers = Set(([target] + scrubbed).compactMap { UUID(uuidString: $0.parentNodeId) })
        for container in containers {
            try await rollupMerkleRoots(containerNodeId: container, now: now)
        }
    }
}
