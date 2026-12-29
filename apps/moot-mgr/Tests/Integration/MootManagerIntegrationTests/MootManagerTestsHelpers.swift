// MootManagerTestsHelpers.swift
//
// The started manager shared by the integration manager suites
// (MootManagerTests.swift and the suite files beside it).

import Testing
import Foundation
import IntellectusLib
import ObserverSink
import PersistenceKit
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Helpers

/// A started manager at a fresh temp store.
func mootManagerMakeStartedManager(
    retentionWindow: TimeInterval = ManagerConfig.defaultRetentionWindow
) async throws -> MootManager {
    let config = ManagerConfig(storeURL: managerTempStoreURL(), retentionWindow: retentionWindow)
    let manager = MootManager(config: config, daemonBase: try closedLoopbackDaemonBase())
    try await manager.start()
    return manager
}
