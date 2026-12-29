// DrawerStore+mutateOperational.swift
//
// `mutateOperational`: Mutate a drawer's operational bitmap and write the audit row atomically.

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
    /// Mutate a drawer's operational bitmap and write the audit row
    /// atomically. The vault-class bit 30 is grow-only: a held bit 30 is kept
    /// even when `newOperational` lacks it, and the write sets bit 30 when the
    /// stored row matches the vault-import rule (so moving the capture channel
    /// cannot take it out of the rule; LOCUSKIT_SPEC § operationalBitmap bit
    /// 30). The ever-accepted bit 31 is sticky the same way: a held bit 31 is
    /// written back even when `newOperational` lacks it (§ operationalBitmap
    /// bit 31).
    public func mutateOperational(
        drawerId: String,
        newOperational: Int64,
        changedBy: String,
        reason: String? = nil,
        now: Date
    ) async throws {
        try Self.validateNonEmpty(drawerId, label: "drawerId")
        try Self.validateNonEmpty(changedBy, label: "changedBy")
        try await gatedColumnWrite(
            drawerId: drawerId, column: .operational,
            newColumnValue: newOperational, changedBy: changedBy, reason: reason, now: now)
    }
}
