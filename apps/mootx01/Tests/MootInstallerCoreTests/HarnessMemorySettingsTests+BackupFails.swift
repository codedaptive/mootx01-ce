import Testing
import Foundation
@testable import MootInstallerCore

extension HarnessMemorySettingsTests {
    enum BackupFailsCall: String, CaseIterable, Sendable { case enable, disable }

    @Test("a failed backup copy makes enable and disable throw with settings.json untouched", arguments: BackupFailsCall.allCases)
    func backupCopyFails(call: BackupFailsCall) throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let claudeDir = home.appendingPathComponent(".claude")
        let settingsURL = claudeDir.appendingPathComponent("settings.json")
        try FileManager.default.createDirectory(at: claudeDir, withIntermediateDirectories: true)
        let starting: [String: Any] = switch call {
        case .enable: ["theme": "dark"]
        case .disable: HarnessMemorySettings.addHookEntry(
            to: ["theme": "dark", "autoMemoryEnabled": false],
            commandPath: HarnessMemorySettings.hookCommandPath(homeDirectory: home))
        }
        try JSONSerialization.data(withJSONObject: starting, options: .sortedKeys).write(to: settingsURL)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        try FileManager.default.createSymbolicLink(
            atPath: claudeDir.appendingPathComponent("settings.json.mootx01-bak-20270115-080000").path,
            withDestinationPath: dir.appendingPathComponent("absent").path)
        let before = try Data(contentsOf: settingsURL)
        let entriesBefore = try FileManager.default.contentsOfDirectory(atPath: claudeDir.path).sorted()

        do {
            switch call {
            case .enable: _ = try HarnessMemorySettings.enable(settingsURL: settingsURL, homeDirectory: home, now: now)
            case .disable: _ = try HarnessMemorySettings.disable(settingsURL: settingsURL, homeDirectory: home, now: now)
            }
            Issue.record("Expected the backup copy to throw")
        } catch let error as CocoaError {
            #expect(error.code == .fileWriteFileExists, "\(error)")
        } catch {
            Issue.record("Expected the copy failure, got \(error)")
        }
        #expect(try Data(contentsOf: settingsURL) == before)
        #expect(try FileManager.default.contentsOfDirectory(atPath: claudeDir.path).sorted() == entriesBefore)
    }
}
