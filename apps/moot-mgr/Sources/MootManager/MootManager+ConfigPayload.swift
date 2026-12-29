// MootManager+ConfigPayload.swift
//
// The `GET /api/config` payload builder.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    /// Build the `GET /api/config` payload: current monitoring config.
    ///
    /// - Returns: A `ConfigPayload`.
    /// - Throws: `StorageError` / `ManagerError.notStarted`.
    public func configPayload() async throws -> ConfigPayload {
        let store = try requireStore()
        let monitoringEnabled = try await store.isMonitoringEnabled()
        return ConfigPayload(
            monitoringEnabled: monitoringEnabled,
            retentionSeconds: Int(exactly: effectiveRetentionWindow.rounded()) ?? Int(max(0, min(effectiveRetentionWindow, Double(Int.max)))),
            retentionCutoff: Self.iso8601String(from: lastRetentionCutoff),
            topologyDefaultView: topologyDefaultView
        )
    }
}
