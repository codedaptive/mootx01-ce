// DrawerStore+ExpungeRules.swift
//
// The ever-accepted check and the public-adjective test for expunge.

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
    /// Whether a drawer row was ever accepted: its state is accepted now, it
    /// carries the sticky operational bit 31, or its audit trail holds an
    /// event whose before or after state is accepted. The audit trail covers
    /// rows accepted before bit 31 was set on them; it is this device's log
    /// and does not sync, which is what the bit is for. Read through the caller's
    /// transaction. A row whose id is not a UUID has no audit row key, so only
    /// its bits are read (`rowID` nil). Internal so the inbound sync seam reads
    /// the same three signs (`InboundSyncStorage`; LOCUSKIT_SPEC § S-3 protects
    /// the row, At the sync seam).
    static func wasEverAccepted(
        adjective: Int64, operational: Int64, rowID: UUID?, auditLog: any AuditLog
    ) async throws -> Bool {
        let accepted = Int64(State.accepted.rawValue)
        if adjective & 63 == accepted { return true }
        if operational & DrawerFeatureFlags.everAccepted.rawValue != 0 { return true }
        guard let rowID else { return false }
        for event in try await auditLog.eventsForRow(rowID) {
            if event.afterBitmaps.adjective & 63 == accepted { return true }
            if let before = event.beforeBitmaps, before.adjective & 63 == accepted { return true }
        }
        return false
    }

    /// Whether a stored adjective bitmap's exportability (bits 12-17) is
    /// exactly public (32). Any other raw, off-scale ones included, is not
    /// public: the exportable-only gate fails closed, as
    /// `Drawer.exportability` decodes an unknown raw as private.
    static func isPublic(adjective: Int64) -> Bool {
        BitField.extractField(adjective, shift: 12, width: 6)
            == Int64(AdjectiveExportability.public_.rawValue)
    }
}
