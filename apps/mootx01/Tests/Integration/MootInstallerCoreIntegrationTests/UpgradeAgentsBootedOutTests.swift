#if os(macOS)
import Foundation
import Testing
@testable import MootInstallerCore

private final class BootedOutLaunchd: @unchecked Sendable {
    private let lock = NSLock()
    private var loaded = false
    private var calls: [[String]] = []
    var all: [[String]] { lock.withLock { calls } }
    var executor: LaunchAgent.LaunchctlExecutor {
        { args in
            self.lock.withLock {
                self.calls.append(args)
                switch args.first {
                case "bootout": self.loaded = false; return (1, "not loaded")
                case "print": return (self.loaded ? 0 : 1, "")
                case "bootstrap": self.loaded = true; return (0, "")
                case "kickstart": return (0, "")
                default: return (1, "unexpected")
                }
            }
        }
    }
}

@Suite("Upgrade booted-out agents", .enabled(
    if: LaunchAgent.launchctlPermitted(homeDirectory: FileManager.default.homeDirectoryForCurrentUser),
    "launchctl is not permitted for the current process home"
))
struct UpgradeAgentsBootedOutTests {
    @Test func stoppingAlreadyAbsentManagerSucceeds() {
        let home = FileManager.default.homeDirectoryForCurrentUser
        let launchd = BootedOutLaunchd()
        let stopped = LaunchAgent.$launchctlExecutor.withValue(launchd.executor) {
            LaunchAgent.stopManager(homeDirectory: home)
        }
        #expect(stopped)
        #expect(launchd.all == [["bootout", "gui/\(getuid())/\(MootPaths.launchAgentLabel)"],
                                ["print", "gui/\(getuid())/\(MootPaths.launchAgentLabel)"]])
    }

    @Test func bootstrapRestartsAlreadyAbsentJob() throws {
        let home = FileManager.default.homeDirectoryForCurrentUser
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("booted-out-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let plist = root.appendingPathComponent("job.plist")
        try Data("plist".utf8).write(to: plist)
        let label = DaemonBundle.launchAgentLabel
        let launchd = BootedOutLaunchd()
        let result = LaunchAgent.$launchctlExecutor.withValue(launchd.executor) {
            LaunchAgent.bootstrapJob(plistURL: plist, label: label, homeDirectory: home)
        }
        #expect(result.ok)
        #expect(launchd.all == [["bootout", "gui/\(getuid())/\(label)"],
                                ["print", "gui/\(getuid())/\(label)"],
                                ["bootstrap", "gui/\(getuid())", plist.path],
                                ["print", "gui/\(getuid())/\(label)"],
                                ["kickstart", "-k", "gui/\(getuid())/\(label)"]])
    }
}
#endif
