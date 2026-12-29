// DrawerStore+MarkSubjectRefused.swift
//
// `markSubjectRefused`: record a producer's refusal to give a drawer a subject.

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
    /// Record that `pipelineVersion` refused to produce a subject for
    /// `drawerId`: the subject stays NULL, `subject_pipeline_version` takes
    /// `subjectRefusedMarker(for:)`, `subject_at` the time, and one sealed
    /// custody event (verb `subjectRefused`, reason = the producer's reason)
    /// lands in the same transaction, the custody shape that
    /// `setSubjectRepresentation` seals.
    ///
    /// - Returns: Count of rows updated (0 = drawer not found, no event).
    @discardableResult
    public func markSubjectRefused(
        drawerId: String,
        pipelineVersion: String,
        reason: String,
        at refusedAt: Date,
        changedBy: String? = nil
    ) async throws -> Int {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        try Self.validateNonEmpty(pipelineVersion, label: "pipelineVersion")
        let rowUuid = try Self.requireUuid(drawerId, label: "drawerId")
        let actor: String
        if let changedBy, !changedBy.isEmpty {
            actor = changedBy
        } else {
            let owner = (try? await readManifest().ownerIdentifier) ?? ""
            actor = owner.isEmpty ? "estate" : owner
        }
        let marker = Self.subjectRefusedMarker(for: pipelineVersion)
        let nowMillis = EpochMillis.from(refusedAt)
        let stamp = try hlc.stamp(now: nowMillis)
        let estate = estateUuid
        return try await sourceTransaction(isolation: .serializable, now: refusedAt) { txn in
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
                verb: "subjectRefused",
                beforeBitmaps: bitmaps,
                afterBitmaps: bitmaps,
                beforeLatticeAnchor: anchor,
                afterLatticeAnchor: anchor,
                actor: actor,
                reason: reason)
            let updated = try await txn.rowStore.update(
                table: "drawers",
                values: [
                    "subject_pipeline_version": .text(marker),
                    "subject_at": .timestamp(refusedAt),
                ],
                where: .eq(Column(table: "drawers", name: "id"), .text(Self.string(row["id"]))) // id-binding: stored-row key
            )
            if updated > 0 {
                try await refreshContentFingerprint(drawerId: drawerId, txn: txn)
                try await txn.auditLog.append(event)
            }
            return updated
        }
    }
}
