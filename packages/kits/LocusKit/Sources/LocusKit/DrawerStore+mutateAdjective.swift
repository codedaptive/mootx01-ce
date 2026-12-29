// DrawerStore+mutateAdjective.swift
//
// `mutateAdjective`: Mutate a drawer's adjective bitmap and append one sealed AuditEvent to the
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
    /// Mutate a drawer's adjective bitmap and append one sealed
    /// AuditEvent to the audit log atomically. Rejects the forbidden
    /// secret+exportable combination (I-22) in the gate's basis
    /// validation before the projection commits. A write that changes any
    /// access field (sensitivity, exportability or trust, bits 6-23) is a
    /// source re-grade: in the same transaction it re-derives those fields on the
    /// drawer's active, pending and contested facts, one audit event per fact written
    /// (`FactSourceRegrade`, LOCUSKIT_SPEC § FACT_SOURCE_REGRADE).
    public func mutateAdjective(
        drawerId: String,
        newAdjective: Int64,
        changedBy: String,
        reason: String? = nil,
        now: Date
    ) async throws {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        try Self.validateNonEmpty(changedBy, label: "changedBy")
        // I-22 (secret+exportable) is enforced inside the gate's basis
        // check (SubstrateLib), so no separate validator is needed —
        // the gate refuses it on this mutation's merged result.
        try await gatedColumnWrite(
            drawerId: drawerId, column: .adjective,
            newColumnValue: newAdjective, changedBy: changedBy, reason: reason, now: now)
    }
}
