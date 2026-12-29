import Foundation
import EstateEncryption
import Testing
@testable import MootInstallerCore
@testable import mootx01

private final class WiringLines: @unchecked Sendable {
    private let lock = NSLock()
    private var lines: [String] = []
    func append(_ line: String) { lock.withLock { lines.append(line) } }
    var all: [String] { lock.withLock { lines } }
}

@Suite("Upgrade agent wiring")
struct UpgradeAgentsWiringTests {
    @Test func childEnvironmentSetsAndRemovesHoldMarker() {
        let marker = UpgradeAgentsHold.childEnvironmentKey
        #expect(marker == "MOOTX01_UPGRADE_AGENTS_HELD")
        let payload = RequiredModels.payloadDirectoryEnvironmentKey
        let base = [marker: "stale", payload: "old", "OTHER": "preserved"]
        #expect(UpgradeCommand.convergenceChildEnvironment(base: base, payloadDirectory: "/payload", agentsHeldByParent: true)
            == [marker: "1", payload: "/payload", "OTHER": "preserved"])
        #expect(UpgradeCommand.convergenceChildEnvironment(base: base, payloadDirectory: "/payload", agentsHeldByParent: false)
            == [payload: "/payload", "OTHER": "preserved"])
        #expect(UpgradeCommand.convergenceChildEnvironment(base: [:], payloadDirectory: "/payload", agentsHeldByParent: true)
            == [marker: "1", payload: "/payload"])
    }

    @Test func heldMarkerRequiresExactlyOne() {
        let key = UpgradeAgentsHold.childEnvironmentKey
        #expect(UpgradeCommand.agentsHeldByParent(environment: [key: "1"]))
        for value in ["", "0", "true", " 1", "1 ", "01"] {
            #expect(!UpgradeCommand.agentsHeldByParent(environment: [key: value]))
        }
        #expect(!UpgradeCommand.agentsHeldByParent(environment: [:]))
    }
    @Test func childArguments() {
        #expect(UpgradeCommand.convergenceChildArguments(db: nil, noRestart: false, agentsHeldByParent: false) == ["upgrade", "--converge-only", "--yes"])
        #expect(UpgradeCommand.convergenceChildArguments(db: nil, noRestart: false, agentsHeldByParent: true) == ["upgrade", "--converge-only", "--yes", "--no-restart"])
        #expect(UpgradeCommand.convergenceChildArguments(db: "work", noRestart: true, agentsHeldByParent: false) == ["upgrade", "--converge-only", "--yes", "--db", "work", "--no-restart"])
        #expect(UpgradeCommand.convergenceChildArguments(db: "work", noRestart: true, agentsHeldByParent: true) == ["upgrade", "--converge-only", "--yes", "--db", "work", "--no-restart"])
    }

    @Test func estatePhaseForwardsFinding() async throws {
        let lines = WiringLines()
        let daemon = EstateEncryptionMigrator.DaemonControl(isRunning: { false }, stop: { true }, start: { true })
        try await ResidentDaemonQuiesce.$emit.withValue({ lines.append($0) }) {
            try await UpgradeCommand.runEstatePhase(route: .estateOnly, residentServes: false,
                finding: .notLive(pid: 57574), daemon: daemon) { _ in }
        }
        #expect(lines.all == ["  resident check: estate.pid names pid 57574, which is not a live mootx01 process with the recorded start token; no resident serves this estate, so the daemon was not stopped"])
    }
}
