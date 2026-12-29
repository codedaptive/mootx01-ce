// DrawerStore+auditEventsForRow.swift
//
// `auditEventsForRow`: Audit-log events for a row, in HLC order — the source of truth
// (single-maker HLC and event integrity: state is the projection, the log is authoritative).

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
    /// Audit-log events for a row, in HLC order — the source of truth
    /// (single-maker HLC and event integrity: state is the projection,
    /// the log is authoritative). Thin pass-through to PersistenceKit's
    /// AuditLog. rowID is the row's UUID per UUID row identity.
    public func auditEventsForRow(_ rowID: UUID) async throws -> [AuditEvent] {
        try await storage.auditLog.eventsForRow(rowID)
    }
}
