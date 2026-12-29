// MootManager+Monitoring.swift
//
// The global monitoring on/off switch.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    // MARK: - Monitoring switch

    /// Set the global monitoring on/off switch.
    ///
    /// Writes the control flag row in the store. This is the broadcast: every
    /// consumer's `PersistenceStatsSink` reads the row on each `receive(_:)`
    /// and goes silent when the flag is "0".
    ///
    /// - Parameter enabled: `true` to enable monitoring fleet-wide; `false` to
    ///   silence all consumers.
    /// - Throws: `StorageError` on I/O failure or `ManagerError.notStarted`.
    public func setMonitoring(_ enabled: Bool) async throws {
        let store = try requireStore()
        try await store.setMonitoringEnabled(enabled)
        logger.info("MootManager monitoring set to \(enabled ? "ON" : "OFF")")
    }

    /// Read the current global monitoring state from the control flag row.
    ///
    /// - Returns: `true` if monitoring is enabled.
    /// - Throws: `StorageError` on I/O failure or `ManagerError.notStarted`.
    public func isMonitoring() async throws -> Bool {
        let store = try requireStore()
        return try await store.isMonitoringEnabled()
    }
}
