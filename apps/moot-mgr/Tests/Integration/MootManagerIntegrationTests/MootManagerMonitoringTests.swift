// MootManagerMonitoringTests.swift
//
// The monitoring switch on a started manager's store.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
import PersistenceKit
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Monitoring switch

struct MootManagerMonitoringTests {

    @Test("Monitoring switch round-trips through the store flag row")
    func monitoringRoundTrip() async throws {
        let manager = try await mootManagerMakeStartedManager()
        defer { Task { await manager.stop() } }

        // ObserverSink's tests pin the fresh-store ON seed.
        try await manager.setMonitoring(false)
        #expect(try await manager.isMonitoring() == false)
        try await manager.setMonitoring(true)
        #expect(try await manager.isMonitoring() == true)
    }

    /// Disabling monitoring survives reopening the store (MOOT_MGR_SPEC line 211).
    @Test func monitoringOffPersistsAcrossRestart() async throws {
        let config = ManagerConfig(storeURL: managerTempStoreURL())
        let first = MootManager(config: config)
        try await first.start()
        try await first.setMonitoring(false)
        await first.stop()
        let second = MootManager(config: config)
        try await second.start()
        defer { Task { await second.stop() } }
        #expect(try await second.isMonitoring() == false)
    }
}
