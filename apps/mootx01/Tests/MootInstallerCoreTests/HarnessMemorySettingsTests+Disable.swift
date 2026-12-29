import Testing
import Foundation
@testable import MootInstallerCore

extension HarnessMemorySettingsTests {
    struct AutoMemoryRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let before: String
        let changed: Bool?
        let after: String
    }

    static let autoMemoryRows: [AutoMemoryRow] = [
        AutoMemoryRow(testDescription: "true is kept", before: #"{"autoMemoryEnabled":true}"#,
                      changed: false, after: #"{"autoMemoryEnabled":true}"#),
        AutoMemoryRow(testDescription: "false is removed", before: #"{"autoMemoryEnabled":false,"keep":1}"#,
                      changed: true, after: "{\n  \"keep\" : 1\n}"),
        AutoMemoryRow(testDescription: "number 0 is kept", before: #"{"autoMemoryEnabled":0}"#,
                      changed: false, after: #"{"autoMemoryEnabled":0}"#),
        AutoMemoryRow(testDescription: "unparsable settings throw and stay as they were", before: #"{"hooks":"#,
                      changed: nil, after: #"{"hooks":"#),
    ]

    @Test("disable removes autoMemoryEnabled only when it is the JSON boolean false", arguments: autoMemoryRows)
    func disableAutoMemory(_ row: AutoMemoryRow) throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let claudeDir = home.appendingPathComponent(".claude")
        let settingsURL = claudeDir.appendingPathComponent("settings.json")
        try FileManager.default.createDirectory(at: claudeDir, withIntermediateDirectories: true)
        try Data(row.before.utf8).write(to: settingsURL)

        if let changed = row.changed {
            #expect(try HarnessMemorySettings.disable(settingsURL: settingsURL, homeDirectory: home) == changed)
        } else {
            #expect(throws: HarnessMemorySettingsParseError.self) {
                try HarnessMemorySettings.disable(settingsURL: settingsURL, homeDirectory: home)
            }
            #expect(try FileManager.default.contentsOfDirectory(atPath: claudeDir.path) == ["settings.json"])
        }
        #expect(try String(contentsOf: settingsURL, encoding: .utf8) == row.after)
    }
}
