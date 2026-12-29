import Foundation
import Testing
@testable import MootInstallerCore

/// A Codex plugin registration that fails part way falls back to skills, against a real temporary home
/// directory: the skill folder the fallback reports must exist after it.
@Suite("Codex plugin failed registration")
struct CodexPluginFailedRegistrationTests {
    final class Runner: CodexPluginCLIRunning, @unchecked Sendable {
        let listing: String?
        let failAt: Int?
        private let lock = NSLock()
        private var calls: [[String]] = []
        init(listing: String? = registeredListing, failAt: Int? = nil) {
            self.listing = listing; self.failAt = failAt
        }
        var arguments: [[String]] { lock.lock(); defer { lock.unlock() }; return calls }
        func run(arguments: [String], homeDirectory: URL) -> String? {
            lock.lock(); defer { lock.unlock() }
            calls.append(arguments)
            if calls.count == failAt { return nil }
            return arguments == ["plugin", "list", "--json"] ? listing : "{}"
        }
    }

    static var registeredListing: String {
        let contents = InstallBundle.embedded.packageFiles(forHostID: "codex")[".codex-plugin/plugin.json"]!
        let manifest = try! JSONSerialization.jsonObject(with: Data(contents.utf8)) as! [String: Any]
        let row: [String: Any] = ["pluginId": "mootx01@mootx01", "installed": true,
            "enabled": true, "version": manifest["version"]!]
        return String(data: try! JSONSerialization.data(withJSONObject: ["installed": [row]]), encoding: .utf8)!
    }

    @Test(arguments: [1, 2]) func failedRegistrationReportsSkillsFallback(failAt: Int) throws {
        let home = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: home) }
        let runner = Runner(failAt: failAt)
        let result = try CodexPluginInstaller.apply(homeDirectory: home,
            binaryPath: "/safe/mootx01", upgradeOnly: false, runner: runner)
        guard case let .pluginFellBackToSkills(path, _) = result else {
            Issue.record("failure falsely reported as installed"); return
        }
        #expect(FileManager.default.fileExists(atPath: path))
        #expect(runner.arguments.count == failAt)
    }
}
