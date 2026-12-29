// EstatePreferenceTable+writeJev.swift — GeniusLocusKit
//
// The audited Jev row write (the table: EstatePreferenceTable.swift).

import Foundation
import PersistenceKit
import SubstrateTypes

extension EstatePreferenceTable {

    /// The audit verb of a Jev row write: an informational event (before and
    /// after bitmaps equal and zero), anchored on the estate, so no unified
    /// audit entry or training lane reads it.
    public static let jevAuditVerb = "preferenceChanged"
    /// The audit actor of a Jev row write.
    public static let jevAuditActor = "estate-preferences"

    /// Write the Jev `rows`, remove the key row when `clearKey`, and append one
    /// audit event per row written, all in one transaction. Each event's
    /// reason is `<row>=<action>`; no value appears in it.
    func writeJev(_ rows: [(EstatePreferenceRow, String, action: String)], clearKey: Bool,
                              now: Date) async throws {
        try await ensure()
        // Stamp and HLC share the codec's guarded millisecond: nearest, not floor,
        // clamped to years 0001-9999, with NaN mapped to 0.
        let nowMs = ISO8601.epochMilliseconds(from: now)
        let stamp = ISO8601.wholeSecondString(epochMilliseconds: nowMs)
        var reasons = rows.map { "\($0.0.rawValue)=\($0.action)" }
        if clearKey { reasons.append("\(EstatePreferenceRow.jevJudgeKey.rawValue)=cleared") }
        let zero: (adjective: Int64, operational: Int64, provenance: Int64) = (0, 0, 0)
        let events = reasons.enumerated().map { index, reason in
            AuditEvent(estateUuid: estateID, rowId: estateID,
                       hlc: HLC(physicalTime: nowMs, logicalCount: Int32(index), nodeID: 0),
                       verb: Self.jevAuditVerb, beforeBitmaps: zero, afterBitmaps: zero,
                       beforeLatticeAnchor: nil,
                       afterLatticeAnchor: SubstrateTypes.LatticeAnchor(udcCode: 0, qidPointer: 0),
                       actor: Self.jevAuditActor, reason: reason)
        }
        try await storage.transaction(isolation: .serializable) { transaction in
            for (row, value, _) in rows {
                _ = try await transaction.rowStore.upsert(table: Self.tableName, values: [
                    "key": .text(row.rawValue), "value": .text(value), "updated_at": .text(stamp)],
                    conflictColumns: ["key"])
            }
            if clearKey {
                _ = try await transaction.rowStore.delete(table: Self.tableName,
                    where: .eq(Column(table: Self.tableName, name: "key"), .text(EstatePreferenceRow.jevJudgeKey.rawValue)))
            }
            for event in events { try await transaction.auditLog.append(event) }
        }
    }
}
