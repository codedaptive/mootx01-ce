import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@testable import mootx01

@Suite("Upgrade stats store")
struct UpgradeStatsStoreTests {
    private enum InjectedFailure: Error, CustomStringConvertible {
        case failed
        var description: String { "upgrade failed" }
    }

    private final class Recorder: @unchecked Sendable {
        private let lock = NSLock()
        private var recorded: [String] = []
        func record(_ value: String) { lock.withLock { recorded.append(value) } }
        var events: [String] { lock.withLock { recorded } }
    }

    @Test(arguments: [
        (5, 7, false, true, ["  ✓ stats store: ObserverSink 5 → 7"]),
        (0, 0, false, true, []),
        (7, 7, false, true, []),
        (0, 0, true, false, ["  ✗ stats store: upgrade failed"]),
    ])
    func upgradeStatsStoreStep(from: Int, to: Int, fails: Bool, expected: Bool, lines: [String]) async {
        var output: [String] = []
        let result = await UpgradeCommand.upgradeStatsStoreStep(upgrade: {
            if fails { throw InjectedFailure.failed }
            return (from: from, to: to)
        }, emit: { output.append($0) })
        #expect(result == expected)
        #expect(output == lines)
    }

    @Test(arguments: [
        (UpgradeCommand.EstateRoute.alreadyCurrent, true),
        (.alreadyCurrent, false),
        (.converge, true),
        (.converge, false),
    ])
    func runInstallEstatePhase(route: UpgradeCommand.EstateRoute, statsSucceeds: Bool) async {
        let recorder = Recorder()
        let steps = InstallConvergence.Steps(
            seedSettings: { recorder.record("settings") },
            requiredModels: { recorder.record("models"); return true },
            pluginPackages: { _ in recorder.record("plugins") },
            permissionTiers: { recorder.record("permissions") },
            restartAgents: { recorder.record("restart") })
        let daemon = EstateEncryptionMigrator.DaemonControl(
            isRunning: { true }, stop: { recorder.record("stop"); return true },
            start: { recorder.record("restore"); return true })
        do {
            try await UpgradeCommand.runInstallEstatePhase(
                route: route, options: UpgradeCommand.installOptions(noRestart: false), steps: steps,
                residentServes: true, daemon: daemon,
                afterEstate: { recorder.record("after") },
                statsStore: { recorder.record("stats"); return statsSucceeds },
                perform: { recorder.record($0.rawValue) })
            #expect(statsSucceeds)
        } catch {
            #expect(!statsSucceeds)
            #expect((error as? ExitCode) == .failure)
        }
        let events = recorder.events
        #expect(Array(events.prefix(5)) == ["settings", "models", "plugins", "permissions", "stats"])
        #expect(events.filter { $0 == "stats" }.count == 1)
        #expect(events.contains("schema"))
        #expect(events.contains("template-fact-reprojection"))
        #expect(events.firstIndex(of: "schema").map { $0 > 4 } == true)
        #expect(events.contains("after"))
        #expect(events.last == "restart")
    }

    @Test(arguments: [
        (true, true, false),
    ])
    func runsInstallRoutine(backfillOnly: Bool, transient: Bool, expected: Bool) {
        #expect(UpgradeCommand.runsInstallRoutine(backfillOnly: backfillOnly, transient: transient) == expected)
    }
}
