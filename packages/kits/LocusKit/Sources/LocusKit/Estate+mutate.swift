// One function of 338 lines (`mutate`, 377 with its doc comment): it stays
// whole under the small-files conversion's no-logic-change rule.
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
    // MARK: - mutate

    /// Mutate a row along one of its mutation axes per cookbook §7.8.3.
    ///
    /// ## Confirmation axis
    /// `.confirm` moves the confirmation axis (provenance bits 18–23,
    /// cookbook §2.5) to `.userConfirmed` via `DrawerStore.mutateProvenance`.
    ///
    /// ## State axis
    /// All other cases move the row's `State` (adjectiveBitmap bits 0–5)
    /// via `DrawerStore.mutateState`, which validates the transition against
    /// the canonical automaton (cookbook §9.2) and emits one sealed
    /// `AuditEvent` atomically. Illegal transitions throw
    /// `LocusKitError.invalidContent` (gate rejects) or
    /// `LocusKitError.disciplineViolation` (guard rejects). Guards:
    ///   - `.resolve`: requires current state == `.contested`
    ///   - `.accept`: requires trust `.canonical`, `.derived` or `.proposed`
    ///     (S-1, cookbook §9.5: accepted is for proposals, not captures). Captures,
    ///     `.ambient` and every undeclared trust raw are refused; an ambient row is
    ///     only active, superseded or decayed (cookbook §2.6).
    ///   - `.revive`: requires current state in Cluster B (isKnewPast)
    ///
    /// ## Adjective axis
    /// `.correctSensitivity`, `.correctTrust`, and `.correctExportability`
    /// refuse every non-active drawer with `disciplineViolation` before
    /// `AuditGate.admit`, whatever the requested value, writing nothing. The
    /// gate's mutate self-loops on pending, contested and accepted serve
    /// identity refresh and other mutate writes, not adjective corrections.
    /// On an active drawer, a correction naming the held value writes nothing.
    /// A changing correction recomposes adjectiveBitmap with
    /// `BitField.writeField` and persists via `DrawerStore.mutateAdjective`,
    /// re-grading the drawer's facts in the same transaction
    /// (`FactSourceRegrade`).
    ///
    /// Every case arm stamps the caller's `now` on its one logical mutation.
    /// The prior state is read before any store write, so the timestamp
    /// is scoped to the single bitmap operation it audits.
    ///
    /// - Parameter now: the instant the verb stamps on the write and its
    ///   audit event.
    func mutate(
        rowID: RowID,
        kind: MutationKind,
        payload: String? = nil,
        now: Date
    ) async throws {
        switch kind {
        case .confirm:
            guard let drawer = try await store.getDrawer(id: rowID) else {
                throw LocusKitError.drawerNotFound(id: rowID)
            }
            // Confirmation lives in provenance bits 18–23; writeField clears
            // that field and ORs in userConfirmed, leaving the other
            // provenance axes intact.
            let newProvenance = BitField.writeField(
                Int64(Confirmation.userConfirmed.rawValue),
                into: drawer.provenance,
                shift: 18, width: 6
            )
            let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
            try await store.mutateProvenance(
                drawerId: rowID,
                newProvenance: newProvenance,
                changedBy: changedBy.isEmpty ? "estate" : changedBy,
                reason: "confirmed via Estate.mutate",
                now: now
            )

        case .reject:
            guard try await store.getDrawer(id: rowID) != nil else {
                throw LocusKitError.drawerNotFound(id: rowID)
            }
            // pending → reject → rejected and contested → reject → rejected
            // per automaton §9.2. A contested memory judged false must be
            // terminally rejectable; the automaton admits both source
            // states via the same verb. The DrawerStore write gate consults
            // SubstrateLib's transition table and will throw
            // `disciplineViolation` if the current state is anything else
            // (e.g. active, accepted), so no extra guard is needed here.
            let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
            try await store.mutateState(
                drawerId: rowID,
                to: .rejected,
                via: .reject,
                changedBy: changedBy.isEmpty ? "estate" : changedBy,
                reason: payload ?? "rejected via Estate.mutate",
                now: now
            )

        case .contest:
            guard try await store.getDrawer(id: rowID) != nil else {
                throw LocusKitError.drawerNotFound(id: rowID)
            }
            // active/pending/accepted → contest → contested (cookbook §9.3).
            let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
            try await store.mutateState(
                drawerId: rowID,
                to: .contested,
                via: .contest,
                changedBy: changedBy.isEmpty ? "estate" : changedBy,
                reason: payload ?? "contested via Estate.mutate",
                now: now
            )

        case .resolve:
            guard let drawer = try await store.getDrawer(id: rowID) else {
                throw LocusKitError.drawerNotFound(id: rowID)
            }
            // Guard: resolve is only legal from .contested per automaton
            // (contested → resolveContest → active). Any other prior state
            // throws before touching the store.
            guard drawer.state == .contested else {
                throw LocusKitError.invalidContent(
                    "resolve: only valid from .contested (current: \(drawer.state))"
                )
            }
            let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
            try await store.mutateState(
                drawerId: rowID,
                to: .active,
                via: .resolveContest,
                changedBy: changedBy.isEmpty ? "estate" : changedBy,
                reason: payload ?? "resolved via Estate.mutate",
                now: now
            )

        case .accept:
            guard let drawer = try await store.getDrawer(id: rowID) else {
                throw LocusKitError.drawerNotFound(id: rowID)
            }
            // S-1 pre-check (cookbook §9.5, §2.6): an accepted row carries a
            // proposal's trust, so only the raws of `.canonical`, `.derived` and
            // `.proposed` are admitted. The raw is tested by name, not by
            // comparison: `Trust` orders `.ambient` (6) above `.canonical` (3), and
            // an undeclared raw decodes to `.ambient`, so a `>= .canonical` test
            // would admit both. Raising this guard before the store call gives a
            // clearer diagnostic than the store's invariant message.
            let trustRaw = Int(BitField.extractField(drawer.adjectiveBitmap, shift: 18, width: 6))
            let admittedTrust: Set<Int> = [
                Trust.canonical.rawValue, Trust.derived.rawValue, Trust.proposed.rawValue,
            ]
            guard admittedTrust.contains(trustRaw) else {
                throw LocusKitError.invalidContent(
                    "accept: S-1 requires trust canonical, derived or proposed (current trust is a capture, ambient or undeclared)"
                )
            }
            // active → promote → accepted per automaton §9.2.
            let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
            try await store.mutateState(
                drawerId: rowID,
                to: .accepted,
                via: .promote,
                changedBy: changedBy.isEmpty ? "estate" : changedBy,
                reason: payload ?? "accepted via Estate.mutate",
                now: now
            )

        case .supersede:
            guard try await store.getDrawer(id: rowID) != nil else {
                throw LocusKitError.drawerNotFound(id: rowID)
            }
            // active/contested/accepted → supersede → superseded (cookbook §9.3;
            // contested per LOCUSKIT_SPEC § 9, supersede; SubstrateLib 2.4.0). Pending is refused
            // by the lifecycle table.
            let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
            try await store.mutateState(
                drawerId: rowID,
                to: .superseded,
                via: .supersede,
                changedBy: changedBy.isEmpty ? "estate" : changedBy,
                reason: payload ?? "superseded via Estate.mutate",
                now: now
            )

        case .revive:
            guard let drawer = try await store.getDrawer(id: rowID) else {
                throw LocusKitError.drawerNotFound(id: rowID)
            }
            // revive restores a terminal-but-recoverable row to active.
            // Legality is decided per source state (cookbook §9.3, §6.2):
            //
            //   decayed   → active   LEGAL (re-observation revives)
            //   withdrawn → active   LEGAL (unwithdraw an explicit retraction)
            //   expired   → active   LEGAL (TTL revive; no fresh TTL until a
            //                               later mutation sets one)
            //   superseded→ active   CONDITIONAL on the lineage rule below
            //   active/pending/contested/accepted   REFUSED (not historical —
            //                               a live row has nothing to revive)
            //   rejected  → active   REFUSED (a review verdict; the recovery
            //                               path is re-propose, not revive)
            //   tombstoned→ active   REFUSED (hard delete; content is erased
            //                               and unrecoverable)
            //
            // Each refusal is a real domain rule surfaced as
            // `disciplineViolation` naming the rule — never `notSupported`.
            switch drawer.state {
            case .decayed, .withdrawn, .expired:
                // Unconditionally recoverable Cluster-B states.
                break
            case .superseded:
                // Lineage rule (cookbook §6.2): a superseded row was
                // replaced by a successor sharing its lineageID. If that
                // successor (or a later link) still lives — i.e. some row
                // in this lineage is in Cluster A — reviving the predecessor
                // would put TWO active rows at the same lineage head. That
                // is a domain contradiction, so revive refuses and names
                // the conflicting successor. When NO living successor
                // remains (it was itself withdrawn/expired/decayed or
                // tombstoned/expunged), the head is vacant and the
                // predecessor may legally reclaim it.
                if let successorID = try await store.livingSuccessorInLineage(
                    lineageID: drawer.lineageID, excludingID: rowID
                ) {
                    throw LocusKitError.disciplineViolation(
                        from: drawer.state.rawValue,
                        to: State.active.rawValue,
                        reason: "revive: superseded row has a living successor "
                            + "(\(successorID)) holding the lineage head; revive the "
                            + "lineage head or withdraw/expunge the successor first"
                    )
                }
            case .active, .pending, .contested, .accepted:
                // Cluster A — already live; nothing to revive.
                throw LocusKitError.disciplineViolation(
                    from: drawer.state.rawValue,
                    to: State.active.rawValue,
                    reason: "revive: row is already live (\(drawer.state)); "
                        + "revive applies only to historical Cluster-B states"
                )
            case .rejected:
                // Cluster C — a review verdict, not a recoverable historical
                // state. Re-entry is via re-proposal, not revive.
                throw LocusKitError.disciplineViolation(
                    from: drawer.state.rawValue,
                    to: State.active.rawValue,
                    reason: "revive: rejected rows are not revivable; a rejection "
                        + "is a review verdict — re-propose the content instead"
                )
            case .tombstoned:
                // Cluster C terminal — content has been erased; the row is
                // gone in every sense but the audit trail.
                throw LocusKitError.disciplineViolation(
                    from: drawer.state.rawValue,
                    to: State.active.rawValue,
                    reason: "revive: tombstoned rows are unrecoverable; the "
                        + "content blob has been expunged"
                )
            }
            // decayed/withdrawn/expired/superseded(head vacant) → active.
            // The automaton legalizes all four via .observe (re-observation
            // revives); the lineage contradiction for superseded was caught
            // above, so by here the transition is unconditionally legal.
            let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
            try await store.mutateState(
                drawerId: rowID,
                to: .active,
                via: .observe,
                changedBy: changedBy.isEmpty ? "estate" : changedBy,
                reason: payload ?? "revived via Estate.mutate",
                now: now
            )

        case .correctSensitivity(let sensitivity):
            guard let drawer = try await store.getDrawer(id: rowID) else {
                throw LocusKitError.drawerNotFound(id: rowID)
            }
            try Self.requireActiveAdjectiveCorrection(drawer.adjectiveBitmap)
            // Sensitivity lives in adjectiveBitmap bits 6–11 (cookbook §2.3,
            // 6-bit scale-gapped field; raws 0/16/32/48 for the four tiers).
            // The correction guard refuses every non-active drawer with
            // disciplineViolation before the gate, whatever the value. The gate's
            // pending/contested/accepted mutate self-loops serve identity refresh
            // and other mutate writes, not corrections. An active held value
            // writes nothing: no re-grade, no audit event, nothing for sync to carry.
            if BitField.extractField(drawer.adjectiveBitmap, shift: 6, width: 6) == Int64(sensitivity.rawValue) {
                return
            }
            let newAdjective = BitField.writeField(
                Int64(sensitivity.rawValue),
                into: drawer.adjectiveBitmap,
                shift: 6, width: 6
            )
            let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
            try await store.mutateAdjective(
                drawerId: rowID,
                newAdjective: newAdjective,
                changedBy: changedBy.isEmpty ? "estate" : changedBy,
                reason: payload ?? "sensitivity corrected via Estate.mutate",
                now: now
            )

        case .correctTrust(let trust):
            guard let drawer = try await store.getDrawer(id: rowID) else {
                throw LocusKitError.drawerNotFound(id: rowID)
            }
            try Self.requireActiveAdjectiveCorrection(drawer.adjectiveBitmap)
            // Trust lives in adjectiveBitmap bits 18–23 (cookbook §2.3,
            // 6-bit gradient field; raws 0–6 for verbatim through ambient).
            // The correction guard refuses every non-active drawer with
            // disciplineViolation before the gate, whatever the value. The gate's
            // pending/contested/accepted mutate self-loops serve identity refresh
            // and other mutate writes, not corrections. An active held value
            // writes nothing: no re-grade, no audit event, nothing for sync to carry.
            if BitField.extractField(drawer.adjectiveBitmap, shift: 18, width: 6) == Int64(trust.rawValue) {
                return
            }
            let newAdjective = BitField.writeField(
                Int64(trust.rawValue),
                into: drawer.adjectiveBitmap,
                shift: 18, width: 6
            )
            let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
            try await store.mutateAdjective(
                drawerId: rowID,
                newAdjective: newAdjective,
                changedBy: changedBy.isEmpty ? "estate" : changedBy,
                reason: payload ?? "trust corrected via Estate.mutate",
                now: now
            )

        case .correctExportability(let exportability):
            guard let drawer = try await store.getDrawer(id: rowID) else {
                throw LocusKitError.drawerNotFound(id: rowID)
            }
            try Self.requireActiveAdjectiveCorrection(drawer.adjectiveBitmap)
            // Exportability lives in adjectiveBitmap bits 12–17 (cookbook §2.3,
            // 6-bit scale-gapped field; raw 0 = private_, raw 32 = public_).
            // writeField clears that 6-bit window and ORs in the new value,
            // preserving all other adjective axes (state, sensitivity, trust,
            // obligation flags). This is the write-side counterpart to the
            // existing `Drawer.exportability` read accessor in Drawer+AdjectiveAccessors.swift.
            // The correction guard refuses every non-active drawer with
            // disciplineViolation before the gate, whatever the value. The gate's
            // pending/contested/accepted mutate self-loops serve identity refresh
            // and other mutate writes, not corrections. An active held value
            // writes nothing: no re-grade, no audit event, nothing for sync to carry.
            if BitField.extractField(drawer.adjectiveBitmap, shift: 12, width: 6) == Int64(exportability.rawValue) {
                return
            }
            let newAdjective = BitField.writeField(
                Int64(exportability.rawValue),
                into: drawer.adjectiveBitmap,
                shift: 12, width: 6
            )
            let changedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
            try await store.mutateAdjective(
                drawerId: rowID,
                newAdjective: newAdjective,
                changedBy: changedBy.isEmpty ? "estate" : changedBy,
                reason: payload ?? "exportability corrected via Estate.mutate",
                now: now
            )

        case .setSubject(let subject):
            guard try await store.getDrawer(id: rowID) != nil else {
                throw LocusKitError.drawerNotFound(id: rowID)
            }
            // Correction write path for the subject trio (SPEC § 14).
            // No bitmap, no state transition, no container-fingerprint
            // rollup — the store verb writes the three columns and seals
            // the "setSubject" custody audit event in one transaction,
            // and enforces the 1–120-char contract (B-18). The caller's
            // `payload` is the audit note (reason), passed through
            // verbatim — nil when the caller supplied none; no
            // synthesized default, so the audit row honestly records
            // that no reason was given. The producer at this boundary is
            // the calling AI, so the pipeline version is ai-v1.
            let subjectChangedBy = (try? await store.readManifest().ownerIdentifier) ?? ""
            _ = try await store.setSubjectRepresentation(
                drawerId: rowID,
                subject: subject,
                pipelineVersion: DrawerStore.subjectPipelineAIV1,
                at: now,
                changedBy: subjectChangedBy.isEmpty ? "estate" : subjectChangedBy,
                reason: payload
            )
        }
    }
}
