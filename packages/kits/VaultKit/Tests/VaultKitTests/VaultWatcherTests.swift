import Testing
import Foundation
@testable import VaultKit
import VaultKitTestSupport

// VaultWatcherTests.swift
//
// Unit tests for VaultWatcher over the in-memory vault (MemoryResidentVaultFiles).
// The watcher tests that need the real disk or the real timer are in
// Tests/Integration/VaultKitIntegrationTests/VaultResidentDiskWatcherTests.swift.

/// Counts `onChange` deliveries.
private actor DeliveryCounter {
    private(set) var count = 0
    func record() { count += 1 }
}

@Suite("VaultWatcher")
struct VaultWatcherTests {

    @Test("start refuses a zero poll interval and leaves the watcher stopped")
    func startRefusesZeroPollInterval() async throws {
        let files = MemoryResidentVaultFiles()
        let watcher = VaultWatcher(files: files, pollIntervalSeconds: 0)
        let counter = DeliveryCounter()

        await #expect(throws: VaultResidentError.invalidPollInterval(setting: "vault poll interval", seconds: 0)) {
            try await watcher.start { _, _ in await counter.record() }
        }

        // A started watcher would deliver this new note on checkNow(); a refused one has no handler.
        files.write("# New", to: files.vaultURL.appendingPathComponent("New.md"))
        await watcher.checkNow()
        #expect(await counter.count == 0)
    }

    @Test("start refuses a negative poll interval without trapping")
    func startRefusesNegativePollInterval() async throws {
        let watcher = VaultWatcher(files: MemoryResidentVaultFiles(), pollIntervalSeconds: -5)

        await #expect(throws: VaultResidentError.invalidPollInterval(setting: "vault poll interval", seconds: -5)) {
            try await watcher.start { _, _ in }
        }
    }
}
