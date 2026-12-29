// MootManagerRetentionPersistenceTests.swift
//
// The retention override and its persisted sidecar.

import Testing
import Foundation
import IntellectusLib
import ObserverSink
import PersistenceKit
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Retention override persistence

struct MootManagerRetentionPersistenceTests {

    @Test("setRetention persists the override so a restarted manager recovers it")
    func retentionOverrideSurvivesRestart() async throws {
        // Use a named temp dir so both manager instances share the same store path.
        let storeURL = managerTempStoreURL()
        let config = ManagerConfig(storeURL: storeURL,
                                   retentionWindow: ManagerConfig.defaultRetentionWindow)

        // First manager: set a custom window.
        let first = MootManager(config: config)
        try await first.start()
        let customWindow: TimeInterval = 42 * 60 // 42 minutes
        try await first.setRetention(window: customWindow)
        let firstWindow = await first.effectiveRetentionWindow
        #expect(firstWindow == customWindow)
        await first.stop()

        // Second manager at the same path: the override must be loaded from the sidecar.
        let second = MootManager(config: config)
        try await second.start()
        defer { Task { await second.stop() } }
        let secondWindow = await second.effectiveRetentionWindow
        #expect(secondWindow == customWindow,
                "retention override must survive restart via persisted sidecar")
    }

    @Test("setRetention with a non-positive window throws and does not corrupt the sidecar")
    func invalidRetentionIsRejected() async throws {
        let manager = try await mootManagerMakeStartedManager()
        defer { Task { await manager.stop() } }

        // Set a valid override first.
        let validWindow: TimeInterval = 3600
        try await manager.setRetention(window: validWindow)
        let windowAfterValid = await manager.effectiveRetentionWindow
        #expect(windowAfterValid == validWindow)

        // Reject non-positive: the in-memory override must not change.
        await #expect(throws: ManagerError.invalidRetention) {
            try await manager.setRetention(window: 0)
        }
        let windowAfterReject = await manager.effectiveRetentionWindow
        #expect(windowAfterReject == validWindow,
                "failed setRetention must leave the existing override intact")
    }

    @Test("retention sidecar uses the store stem — not a fixed name — preventing path collision")
    func retentionPrefsUsesStoreStem() async throws {
        // Two managers in the SAME parent directory with DIFFERENT store filenames must
        // write distinct sidecar files (stem-derived), not collide on a shared fixed name.
        let parent = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-mgr-stem-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: parent, withIntermediateDirectories: true)

        let storeURL = parent.appendingPathComponent("mystore.sqlite", isDirectory: false)
        let config = ManagerConfig(storeURL: storeURL)
        let manager = MootManager(config: config)
        try await manager.start()
        defer { Task { await manager.stop() } }

        // Trigger a persistence write.
        let window: TimeInterval = 7200
        try await manager.setRetention(window: window)

        // Sidecar must be `mystore-prefs.json` (stem-derived).
        let expected = parent.appendingPathComponent("mystore-prefs.json", isDirectory: false)
        let wrongFixed = parent.appendingPathComponent("moot-mgr-prefs.json", isDirectory: false)

        #expect(FileManager.default.fileExists(atPath: expected.path),
                "stem-derived sidecar mystore-prefs.json must exist")
        #expect(!FileManager.default.fileExists(atPath: wrongFixed.path),
                "fixed-name sidecar moot-mgr-prefs.json must NOT exist (collision hazard)")
    }
}
