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
    // MARK: - expunge

    /// Expunge a row (hard remove). Per cookbook §10.5: tombstones
    /// the row, zeroes its content blob, sets the
    /// `dreaming_recalc_required` worklist marker (adjective bit 26)
    /// synchronously, leaves aggregates untouched (§9.5.1: already
    /// de-identified statistical roll-ups), and emits a sealed audit
    /// event so the fact-of-expunge is preserved (I-6).
    /// Lineage siblings are scrubbed alongside unless skipped above the
    /// caller's unlock (`sensitivityCeiling`, read up; counted, never named,
    /// LOCUSKIT_SPEC § B-8c), skipped as not public under the caller's
    /// exportable-only posture (`exportableOnly`; counted, never named), or
    /// refused (ever accepted (S-3), an id that is
    /// not a UUID, or refused by the gate (a corrupt row only)), which leaves
    /// them byte-identical. A target above the unlock is skipped with no
    /// error; a target within it that was ever accepted is refused outright
    /// (S-3 protects the row).
    ///
    /// Cookbook preconditions: "None beyond row existing." The
    /// `confirmation: Bool` parameter is a caller-supplied safety
    /// check; expunge is destructive (the verbatim content is gone
    /// after this call returns) so the API requires an explicit
    /// `true` to proceed. Estate-level toggles (a GDPR-style
    /// per-estate "expunge_allowed" one-way ratchet) are not in
    /// cookbook and not enforced here; they would layer on top of this
    /// primitive.
    ///
    /// The cross-kit vector delete (§10.5 second postcondition) is
    /// GLK's orchestration responsibility; see GENIUSLOCUSKIT_SPEC §B-2a.
    /// LocusKit's expunge is the storage-layer half: it tombstones the
    /// drawer, zeroes the content, and seals the audit event. GLK's
    /// `GeniusLocusKit.expunge` does not call this method. It calls
    /// `expungeReturningUnsealedEvent`, then `corpus.removeContent(id:now:)` and (for `.glk`
    /// estates) `VectorStore.deleteAllVectors`, and seals the audit event last.
    /// Callers that bypass GLK and reach the estate directly must perform their
    /// own vector cleanup.
    ///
    /// Throws:
    ///   - `LocusKitError.invalidContent("expunge requires confirmation")`
    ///     if `confirmation == false`
    ///   - `LocusKitError.drawerNotFound(id:)` if the row does not exist
    ///   - `LocusKitError.disciplineViolation(from:to:reason:)` with reason
    ///     `DrawerStore.everAcceptedExpungeRefusal` if the drawer was ever
    ///     accepted (LOCUSKIT_SPEC § S-3 protects the row)
    ///   - `LocusKitError.invalidContent("expunge rejected by gate: ...")`
    ///     if the prior state cannot transition via `.tombstone`
    ///
    /// The audit event is sealed atomically inside the storage transaction —
    /// correct for direct callers that own the full expunge. GeniusLocusKit's
    /// two-step §B-2a orchestration (seal after cross-kit vector delete) must
    /// use `expungeReturningUnsealedEvent(rowID:reason:confirmation:sensitivityCeiling:exportableOnly:now:)` instead;
    /// that method is the only path that defers the seal. `expunge()` has no
    /// `sealAudit` parameter, so no caller of it can suppress the audit event.
    ///
    /// Returns the full `DrawerStore.ExpungeOutcome`. `skippedAboveUnlock`
    /// counts records whose tier, read up, exceeds `sensitivityCeiling`, the
    /// caller's unlock (LOCUSKIT_SPEC § B-8c): a skipped target is 1 with
    /// nothing written and no error. `skippedNotExportable` counts records
    /// skipped as not public under `exportableOnly`, the same way.
    /// `refusedSiblingIDs` names every lineage
    /// member within the unlock not tombstoned: S-3-refused (rows that were
    /// ever accepted), id-refused (an id that is not a UUID) or gate-refused
    /// (a corrupt row only); `scrubbedIDs` names the target and every sibling
    /// scrubbed. `auditEvent` is nil on this path because the event was sealed
    /// inside the transaction. The result is
    /// deliberately NOT `@discardableResult`: an expunge that refused a
    /// sibling is not a success, and a layer that summarises it as one is the
    /// defect (SPEC B-8b). Every caller must consume the outcome and
    /// propagate — or explicitly acknowledge — the refusal.
    func expunge(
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
            sealAudit: true,
            sensitivityCeiling: sensitivityCeiling,
            exportableOnly: exportableOnly
        )
        try await rollupScrubbedContainers(outcome, target: drawer, now: now)
        // Invariant (SPEC B-8b): an expunge that refused a sibling
        // is not a success, and a layer that summarises it as one is the
        // defect. The outcome — including refusedSiblingIDs — is returned
        // whole so no consumer above this boundary can mistake a partial
        // expunge for a complete one.
        return outcome
    }
}
