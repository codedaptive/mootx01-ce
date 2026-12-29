// DrawerStore+auditEventCountForRow.swift
//
// `auditEventCountForRow`: Count of audit-log events for a row.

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
    /// Count of audit-log events for a row.
    public func auditEventCountForRow(_ rowID: UUID) async throws -> Int {
        try await storage.auditLog.eventsForRow(rowID).count
    }
}
