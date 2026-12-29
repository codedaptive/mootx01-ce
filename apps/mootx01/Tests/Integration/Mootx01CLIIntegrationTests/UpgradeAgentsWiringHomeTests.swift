#if os(macOS)
import Foundation
import Testing
@testable import MootInstallerCore
@testable import mootx01

private final class WiringLaunchctlCalls: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func record() { lock.withLock { count += 1 } }
    var total: Int { lock.withLock { count } }
}

@Suite("Upgrade hold home wiring", .quietOutput)
struct UpgradeAgentsWiringHomeTests {
    @Test func noRestartAndScratchHomeHaveNoHold() {
        let home = URL(fileURLWithPath: "/tmp/upgrade-wiring-\(UUID().uuidString)")
        let calls = WiringLaunchctlCalls()
        LaunchAgent.$launchctlExecutor.withValue({ _ in calls.record(); return (code: 0, output: "") }) {
            if let _ = UpgradeCommand.upgradeAgentsHold(noRestart: true, home: FileManager.default.homeDirectoryForCurrentUser) {
                Issue.record("no-restart must not create a hold")
            }
            if let _ = UpgradeCommand.upgradeAgentsHold(noRestart: false, home: home) {
                Issue.record("scratch home must not create a hold")
            }
        }
        #expect(calls.total == 0)
    }
}
#endif
