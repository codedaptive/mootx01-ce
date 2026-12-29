// GeniusLocusKit+auditRows.swift
//
// The audit-log read shared by the formal concept analysis entry points.

import Foundation
import MootProductIdentity
import OSLog
import SubstrateML
import SubstrateTypes

// MARK: - Internal helpers

extension GeniusLocusKit {

    /// Read the estate's current audit log and convert it to
    /// `RowAttributeView` rows for FCA materialisation.
    ///
    /// Conversion mirrors `toRowAuditEntry` in GeniusLocusKit+mineAprioriRules.swift,
    /// which is `fileprivate` to that file and therefore not callable
    /// here. The mapping is identical: `.bitmap` and `.integer` are
    /// forwarded; `.string`, `.bytes`, and `.null` become `.null`
    /// (no canonical 6-bit Item encoding exists for those types).
    func auditRows(for estate: EstateHandle) async throws -> [RowAttributeView] {
        let auditLog = try await currentAuditLog(in: estate)
        let entries: [RowAuditEntry] = auditLog.orderedEntries.map { entry in
            let rowValue: RowAuditValue
            switch entry.afterValue {
            case .null:
                rowValue = .null
            case .bitmap(let v):
                rowValue = .bitmap(v)
            case .integer(let n):
                rowValue = .integer(n)
            case .string, .bytes:
                // No canonical 6-bit Item encoding for strings or bytes.
                rowValue = .null
            }
            return RowAuditEntry(
                rowID: entry.rowID,
                tier: entry.tier.rawValue,
                fieldPath: entry.fieldPath,
                hlc: entry.hlc,
                value: rowValue
            )
        }
        return RowAttributeView.from(auditEntries: entries)
    }
}
