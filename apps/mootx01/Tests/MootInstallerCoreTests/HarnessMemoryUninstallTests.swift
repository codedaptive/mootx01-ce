import Testing
import Foundation
@testable import MootInstallerCore

@Suite("HarnessMemory uninstall cleanup")
struct HarnessMemoryUninstallTests {
    typealias Step = HarnessMemoryUninstall.Step
    enum Settings: Sendable { case none, enabled, unparsable, cleaned }
    enum Hook: Sendable { case none, script, directory }
    enum ClaudeMD: Sendable { case none, block, directory, cleaned }

    struct Failed: Sendable {
        let at: Step
        let reason: String?
        let settingsRestored: Bool
        let hookRemoved: Bool
    }

    struct Row: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let seed: (Settings, Hook, ClaudeMD)
        let returns: Bool?
        let failed: Failed?
        let steps: [Step]
        let after: (Settings, Hook, ClaudeMD)
    }

    static let unparsable = #"{"hooks":"#
    static let existing = "# Existing content\n"

    static let rows: [Row] = [
        Row(testDescription: "enabled fixture cleaned", seed: (.enabled, .script, .block), returns: true,
            failed: nil, steps: [.settings, .hook, .claudeMD], after: (.cleaned, .none, .cleaned)),
        Row(testDescription: "clean fixture is a no-op", seed: (.none, .none, .none), returns: false,
            failed: nil, steps: [.settings, .hook, .claudeMD], after: (.none, .none, .none)),
        Row(testDescription: "unparsable settings stop before anything", seed: (.unparsable, .script, .block),
            returns: nil, failed: Failed(at: .settings, reason: nil, settingsRestored: false, hookRemoved: false),
            steps: [], after: (.unparsable, .script, .block)),
        Row(testDescription: "directory at the hook path stays", seed: (.enabled, .directory, .block),
            returns: nil,
            failed: Failed(at: .hook, reason: "a directory, not the hook script mootx01 placed",
                           settingsRestored: true, hookRemoved: false),
            steps: [.settings], after: (.cleaned, .directory, .block)),
        Row(testDescription: "CLAUDE.md step fails", seed: (.enabled, .script, .directory), returns: nil,
            failed: Failed(at: .claudeMD, reason: nil, settingsRestored: true, hookRemoved: true),
            steps: [.settings, .hook], after: (.cleaned, .none, .directory)),
    ]

    @Test("remove", arguments: rows)
    func remove(_ row: Row) throws {
        let sandbox = try makeSandboxDir(tag: "uninstall")
        defer { cleanupSandbox(sandbox) }
        let fm = FileManager.default
        let home = sandbox.appendingPathComponent("home")
        let settingsURL = home.appendingPathComponent(".claude/settings.json")
        let claudeURL = HarnessMemoryPaths.globalCLAUDEMDURL(homeDirectory: home)
        let hookURL = HarnessMemoryPaths.hookScriptURL(homeDirectory: home)
        let hookPath = hookURL.path
        try fm.createDirectory(at: hookURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        try fm.createDirectory(at: settingsURL.deletingLastPathComponent(), withIntermediateDirectories: true)

        switch row.seed.0 {
        case .enabled:
            let hookEntry: [String: Any] = [
                "matcher": "Write|Edit|MultiEdit",
                "hooks": [["type": "command", "command": hookPath] as [String: Any]],
            ]
            let settings: [String: Any] = ["autoMemoryEnabled": false, "hooks": ["PreToolUse": [hookEntry]]]
            try JSONSerialization.data(withJSONObject: settings).write(to: settingsURL)
        case .unparsable: try Data(Self.unparsable.utf8).write(to: settingsURL)
        case .none, .cleaned: break
        }
        switch row.seed.1 {
        case .script: try "#!/bin/sh\nexec mootx01 hook-capture\n".write(to: hookURL, atomically: true, encoding: .utf8)
        case .directory: try fm.createDirectory(at: hookURL, withIntermediateDirectories: true)
        case .none: break
        }
        switch row.seed.2 {
        case .block:
            try HarnessMemoryCLAUDE.mergeBlock(into: Self.existing).write(to: claudeURL, atomically: true, encoding: .utf8)
        case .directory: try fm.createDirectory(at: claudeURL, withIntermediateDirectories: true)
        case .none, .cleaned: break
        }

        var steps: [Step] = []
        let result = Result { try HarnessMemoryUninstall.remove(homeDirectory: home) { steps.append($0) } }
        #expect(steps == row.steps)
        switch (result, row.failed) {
        case let (.success(returned), nil):
            #expect(returned == row.returns)
        case let (.failure(error), expected?):
            let failure = try #require(error as? HarnessMemoryUninstall.Failure)
            let path = [Step.settings: settingsURL, .hook: hookURL, .claudeMD: claudeURL][expected.at]?.path
            #expect(failure.path == path)
            if let reason = expected.reason { #expect(failure.reason == reason) }
            #expect(failure.settingsRestored == expected.settingsRestored)
            #expect(failure.hookRemoved == expected.hookRemoved)
        default:
            Issue.record("unexpected result \(result)")
        }

        switch row.after.0 {
        case .none: #expect(!fm.fileExists(atPath: settingsURL.path))
        case .unparsable: #expect(try String(contentsOf: settingsURL, encoding: .utf8) == Self.unparsable)
        case .cleaned, .enabled:
            let updated = try #require(
                try JSONSerialization.jsonObject(with: Data(contentsOf: settingsURL)) as? [String: Any]
            )
            #expect(updated["autoMemoryEnabled"] == nil)
            #expect(!HarnessMemorySettings.hasHookEntry(in: updated, commandPath: hookPath))
        }
        var isDirectory: ObjCBool = false
        let hookThere = fm.fileExists(atPath: hookPath, isDirectory: &isDirectory)
        switch row.after.1 {
        case .none: #expect(!hookThere)
        case .script: #expect(hookThere && !isDirectory.boolValue)
        case .directory: #expect(hookThere && isDirectory.boolValue)
        }
        let claudeMD = try? String(contentsOf: claudeURL, encoding: .utf8)
        switch row.after.2 {
        case .none: #expect(!fm.fileExists(atPath: claudeURL.path))
        case .block: #expect(claudeMD == HarnessMemoryCLAUDE.mergeBlock(into: Self.existing))
        case .cleaned: #expect(claudeMD == Self.existing)
        case .directory: #expect(fm.fileExists(atPath: claudeURL.path, isDirectory: &isDirectory) && isDirectory.boolValue)
        }
    }
}
