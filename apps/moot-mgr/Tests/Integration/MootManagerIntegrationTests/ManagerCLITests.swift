// ManagerCLITests.swift
//
// CLI dispatch against a started manager.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
import PersistenceKit
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - CLI dispatch

struct ManagerCLITests {

    @Test("run drives the manager: monitoring on/off/status and status")
    func runDispatch() async throws {
        let manager = try await mootManagerMakeStartedManager()
        defer { Task { await manager.stop() } }
        let now = Date(timeIntervalSince1970: 1234)

        let on = try await ManagerCLI.run(.monitoringOn, manager: manager, now: now)
        #expect(on == "monitoring: ON")
        #expect(try await manager.isMonitoring() == true)

        let statusLine = try await ManagerCLI.run(.monitoringStatus, manager: manager, now: now)
        #expect(statusLine == "monitoring: ON")

        let off = try await ManagerCLI.run(.monitoringOff, manager: manager, now: now)
        #expect(off == "monitoring: OFF")
        #expect(try await manager.isMonitoring() == false)

        let full = try await ManagerCLI.run(.status, manager: manager, now: now)
        #expect(full.contains("moot-mgr status"))

        let retention = try await ManagerCLI.run(.retentionRun, manager: manager, now: now)
        #expect(retention.hasPrefix("retention: rolled off "))
    }
}
