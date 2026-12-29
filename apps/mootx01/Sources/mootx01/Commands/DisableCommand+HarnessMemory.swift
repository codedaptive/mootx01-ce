import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore

extension DisableCommand {
    func disableHarnessMemory() async throws {
        let home = FileManager.default.homeDirectoryForCurrentUser
        let settingsURL = MootPaths.globalClaudeSettingsURL(homeDirectory: home)
        let hookURL = HarnessMemoryPaths.hookScriptURL(homeDirectory: home)

        let decision: HarnessMemoryDisableGate.Decision
        do {
            decision = try HarnessMemoryDisableGate.decide(
                readSettings: { try HarnessMemorySettings.readSettingsStrict(at: settingsURL) },
                homeDirectory: home, yes: yes
            )
        } catch let error as HarnessMemorySettingsParseError {
            let failure = Self.parseFailure(error)
            Logging.stderr.log(failure.stderr)
            throw failure.exitCode
        }
        guard decision == .proceed else { return }

        try HarnessMemoryUninstall.remove(homeDirectory: home) {
            print(Self.harnessStepLine($0, hookPath: hookURL.path))
        }
        print("  ✓ Harness Memory Mode disabled")

        let port = MootPaths.resolvedResidentPort(dataDir: EstateCatalog.configurationDirectory)
        let daemon = LiveDaemonClient(port: port)

        if !noRestore, await !daemon.ping() {
            print()
            print("Note: daemon not reachable — cannot offer estate restore.")
            print("Estate memories remain in the estate and can be recalled with moot_memory_search.")
            return
        }

        print()
        if !noRestore {
            print("Checking estate for memories to restore...")
        }
        if let results = await HarnessMemoryRestore.restoreMemories(
            homeDirectory: home,
            daemon: daemon,
            readLine: { readLine() },
            write: { print($0, terminator: "") },
            restoreAll: restoreAll,
            yes: yes,
            noRestore: noRestore
        ) {
            Self.restoreSummaryLines(results).forEach { print($0) }
        }
    }

    static func restoreSummaryLines(_ results: [RestoreResult]) -> [String] {
        var restored = 0
        var skipped = 0
        var failed = 0
        for r in results {
            switch r.outcome {
            case .restored: restored += 1
            case .skipped: skipped += 1
            case .failed: failed += 1
            }
        }
        let summary = "Restore complete: restored \(restored), skipped \(skipped), failed \(failed)"
        guard let listingFailure = HarnessMemoryRestore.listingFailure(in: results) else { return [summary] }
        return ["  ✗ estate memories could not be listed: \(listingFailure)", summary]
    }
}
