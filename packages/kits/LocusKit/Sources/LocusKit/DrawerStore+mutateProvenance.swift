// DrawerStore+mutateProvenance.swift
//
// `mutateProvenance`: Mutate a drawer's provenance bitmap and append one sealed AuditEvent to the
// audit log atomically.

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
    /// Mutate a drawer's provenance bitmap and append one sealed
    /// AuditEvent to the audit log atomically. The prior value is
    /// read under the write lock so the event's before/after
    /// snapshot reflects the actual transition. Throws drawerNotFound
    /// (transaction rolls back, no event) when the drawer is absent.
    public func mutateProvenance(
        drawerId: String,
        newProvenance: Int64,
        changedBy: String,
        reason: String? = nil,
        now: Date
    ) async throws {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        try Self.validateNonEmpty(changedBy, label: "changedBy")

        try await gatedColumnWrite(
            drawerId: drawerId, column: .provenance,
            newColumnValue: newProvenance, changedBy: changedBy, reason: reason, now: now)
    }
}
