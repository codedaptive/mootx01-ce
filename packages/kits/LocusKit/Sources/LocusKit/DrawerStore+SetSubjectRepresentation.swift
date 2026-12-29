// DrawerStore+SetSubjectRepresentation.swift
//
// `setSubjectRepresentation`: the subject trio write.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Write the subject line of one drawer — all three columns in ONE
    /// atomic UPDATE (NULL together or populated together) PLUS a sealed
    /// `"setSubject"` custody audit event, committed together in one
    /// transaction: the column write and the audit append succeed or fail
    /// together. No supersession cascade, no
    /// lifecycle or lineage field touched, and no content digest/revision
    /// bump (the subject is returned, never indexed, so no index job is emitted).
    ///
    /// The custody event is constructed directly on the existing
    /// `AuditEvent` shape (the `"expungeOrphan"` precedent: a custom verb
    /// string is preserved verbatim in the substrate trail; GLK's
    /// AuditBridge collapses unknown verbs to `.mutate`). Bitmaps and
    /// anchor are unchanged, so before == after on every value field —
    /// the row records WHO changed the subject, WHEN, and WHY. The prior
    /// subject text is deliberately NOT preserved: the audit shape
    /// carries no text values, subject is derived from `content`, and
    /// content has its own audit trail — custody row + content trail
    /// reconstructs the picture.
    ///
    /// Enforces the subject LENGTH CONTRACT at the storage boundary: the
    /// AI-facing register caps the sentence at 120 characters so contact-
    /// sheet rows keep near-uniform context cost. Enforced here — the
    /// last common gate under every producer (filing AI, backfill AI,
    /// model rider) — so no producer can quietly inflate the row budget.
    ///
    /// The event id is the `AuditEvent` default (a random UUID), the same
    /// accepted divergence from the Rust port's content-ID as documented at
    /// `sealExpungeOrphanAudit`.
    ///
    /// - Parameters:
    ///   - drawerId: The drawer row id (`Drawer.id`).
    ///   - subject: The one-sentence AI-facing subject (≤ 120 characters).
    ///   - pipelineVersion: Producer contract/provenance tier ("ai-v1",
    ///     "minillm-v1").
    ///   - at: Generation instant (deterministic clock — passed in, never
    ///     read here).
    ///   - changedBy: Audit actor. `nil` (the default, used by the
    ///     backfill path through `Estate.setSubjectRepresentation`)
    ///     resolves to the manifest owner, or "estate" when empty.
    ///   - reason: The caller's audit note. `nil` when none was supplied —
    ///     the audit row is still sealed (absent reason ≠ absent row).
    /// - Returns: Count of rows updated (0 = drawer not found, in which
    ///   case no audit event is sealed; 1 = success).
    public func setSubjectRepresentation(
        drawerId: String,
        subject: String,
        pipelineVersion: String,
        at generatedAt: Date,
        changedBy: String? = nil,
        reason: String? = nil
    ) async throws -> Int {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        try Self.validateNonEmpty(subject, label: "subject")
        try Self.validateNonEmpty(pipelineVersion, label: "pipelineVersion")
        guard subject.count <= Self.subjectLengthContract else {
            throw LocusKitError.invalidContent(
                "subject exceeds the \(Self.subjectLengthContract)-character length contract "
                + "(\(subject.count) characters); the AI-facing register requires one capped sentence")
        }
        let rowUuid = try Self.requireUuid(drawerId, label: "drawerId")
        let actor: String
        if let changedBy, !changedBy.isEmpty {
            actor = changedBy
        } else {
            let owner = (try? await readManifest().ownerIdentifier) ?? ""
            actor = owner.isEmpty ? "estate" : owner
        }
        let nowMillis = EpochMillis.from(generatedAt)
        let stamp = try hlc.stamp(now: nowMillis)
        let estate = estateUuid
        return try await sourceTransaction(isolation: .serializable, now: generatedAt) { txn in
            // Read the current row inside the transaction for the custody
            // event's value fields. An absent row preserves the historical
            // contract: 0, no audit row, no error.
            let row = try await LocusID.preferredRow(table: "drawers", id: drawerId, rows: txn.rowStore)
            guard let row else { return 0 }
            let bitmaps = (
                adjective: Self.int64(row["adjectiveBitmap"]),
                operational: Self.int64(row["operationalBitmap"]),
                provenance: Self.int64(row["provenance"])
            )
            let anchor = SubstrateTypes.LatticeAnchor.udc(Self.string(row["udcCode"]))
            let event = AuditEvent(
                estateUuid: estate,
                rowId: rowUuid,
                hlc: stamp,
                verb: "setSubject",
                beforeBitmaps: bitmaps,
                afterBitmaps: bitmaps,
                beforeLatticeAnchor: anchor,
                afterLatticeAnchor: anchor,
                actor: actor,
                reason: reason)
            let updated = try await txn.rowStore.update(
                table: "drawers",
                values: [
                    "subject": .text(subject),
                    "subject_pipeline_version": .text(pipelineVersion),
                    "subject_at": .timestamp(generatedAt),
                ],
                where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"]))) // id-binding: stored-row key
            )
            if updated > 0 {
                // Blanket fingerprint rule: every `drawers` write refreshes
                // content_fingerprint in the same transaction.
                try await refreshContentFingerprint(drawerId: drawerId, txn: txn)
                try await txn.auditLog.append(event)
            }
            return updated
        }
    }
}
