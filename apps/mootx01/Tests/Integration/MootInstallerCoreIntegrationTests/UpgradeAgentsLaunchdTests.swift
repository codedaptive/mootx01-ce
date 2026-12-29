#if os(macOS)
import Foundation
import Testing
@testable import MootInstallerCore

private final class LaunchdCalls: @unchecked Sendable {
    private let lock = NSLock()
    private var values: [[String]] = []
    var all: [[String]] { lock.withLock { values } }
    var executor: LaunchAgent.LaunchctlExecutor {
        { args in
            self.lock.withLock { self.values.append(args) }
            return (code: args.first == "print" ? 1 : 0, output: "")
        }
    }
}

@Suite("Upgrade launchd isolation")
struct UpgradeAgentsLaunchdTests {
    @Test func scratchHomeHasNoHoldOrLaunchctlCalls() {
        let calls = LaunchdCalls()
        let home = URL(fileURLWithPath: "/tmp/upgrade-hold-\(UUID().uuidString)")
        let hold = LaunchAgent.$launchctlExecutor.withValue(calls.executor) {
            UpgradeAgentsHold.launchd(homeDirectory: home, restart: {})
        }
        if let _ = hold { Issue.record("scratch home must not create a hold") }
        #expect(calls.all.isEmpty)
    }

    @Test(.enabled(
        if: LaunchAgent.launchctlPermitted(homeDirectory: FileManager.default.homeDirectoryForCurrentUser),
        "launchctl is not permitted for the current process home"
    ))
    func stopManagerUsesManagerLabel() {
        let home = FileManager.default.homeDirectoryForCurrentUser
        let calls = LaunchdCalls()
        LaunchAgent.$launchctlExecutor.withValue(calls.executor) {
            #expect(LaunchAgent.stopManager(homeDirectory: home))
        }
        #expect(calls.all == [["bootout", "gui/\(getuid())/\(MootPaths.launchAgentLabel)"],
                              ["print", "gui/\(getuid())/\(MootPaths.launchAgentLabel)"]])
    }

    @Test(.enabled(
        if: LaunchAgent.launchctlPermitted(homeDirectory: FileManager.default.homeDirectoryForCurrentUser),
        "launchctl is not permitted for the current process home"
    ))
    func stopBundleUsesBundleLabel() {
        let home = FileManager.default.homeDirectoryForCurrentUser
        let calls = LaunchdCalls()
        LaunchAgent.$launchctlExecutor.withValue(calls.executor) {
            #expect(LaunchAgent.stopDaemonBundle(homeDirectory: home))
        }
        #expect(calls.all == [["bootout", "gui/\(getuid())/\(DaemonBundle.launchAgentLabel)"],
                              ["print", "gui/\(getuid())/\(DaemonBundle.launchAgentLabel)"]])
    }

    @Test func stopManagerRefusesScratchHome() {
        let calls = LaunchdCalls()
        let home = URL(fileURLWithPath: "/tmp/upgrade-manager-\(UUID().uuidString)")
        let stopped = LaunchAgent.$launchctlExecutor.withValue(calls.executor) {
            LaunchAgent.stopManager(homeDirectory: home)
        }
        #expect(!stopped)
        #expect(calls.all.isEmpty)
    }
}
#endif
