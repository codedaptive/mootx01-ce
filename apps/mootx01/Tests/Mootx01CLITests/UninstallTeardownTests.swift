import ArgumentParser
import Foundation
import MootInstallerCore
import Testing
@testable import mootx01

@Suite("Uninstall teardown restores Codex memory first")
struct UninstallTeardownTests {
    enum JSONSeed: Sendable { case mootOnly, garbage }
    enum JSONAfter: Sendable { case unchanged, disabled }

    struct TeardownCase: Sendable, CustomTestStringConvertible {
        var testDescription: String
        var json: JSONSeed
        var toml: String?
        var tomlMode: Int?
        var restores: Bool
        var fails: Bool
        var removalRuns: Int
        var capturedToml: String?
        var jsonAfter: JSONAfter
        var tomlAfter: String?
        var removesHarness = true
        var harness: HarnessSeed = .none
        var hookAtRemoval: Bool? = nil
    }

    enum HarnessSeed: Sendable { case none, enabledHook, claudeMDIsDirectory, settingsUnparsable, hookIsDirectory }

    static let disabledToml = "model = \"gpt-5\"\n\n[features]\nmemories = false\n\n"
        + "[memories]\ngenerate_memories = false\nuse_memories = false\n"
    static let restoredToml = "model = \"gpt-5\"\n\n[features]\nmemories = true\n\n"
        + "[memories]\nuse_memories = true\n"

    static let cases: [TeardownCase] = [
        TeardownCase(testDescription: "moot-only restores before removal", json: .mootOnly, toml: disabledToml,
                     restores: true, fails: false, removalRuns: 1, capturedToml: restoredToml,
                     jsonAfter: .disabled, tomlAfter: restoredToml),
        TeardownCase(testDescription: "garbage config.json stops uninstall", json: .garbage, toml: disabledToml,
                     restores: true, fails: true, removalRuns: 0, capturedToml: nil,
                     jsonAfter: .unchanged, tomlAfter: disabledToml),
        TeardownCase(testDescription: "unreadable config.toml stops uninstall", json: .mootOnly,
                     toml: disabledToml, tomlMode: 0o000, restores: true, fails: true, removalRuns: 0,
                     capturedToml: nil, jsonAfter: .unchanged, tomlAfter: disabledToml),
        TeardownCase(testDescription: "absent config.toml is not created", json: .mootOnly, toml: nil,
                     restores: true, fails: false, removalRuns: 1, capturedToml: nil,
                     jsonAfter: .disabled, tomlAfter: nil),
        TeardownCase(testDescription: "other --target leaves Codex memory alone", json: .mootOnly,
                     toml: disabledToml, restores: false, fails: false, removalRuns: 1,
                     capturedToml: disabledToml, jsonAfter: .unchanged, tomlAfter: disabledToml,
                     removesHarness: false),
        TeardownCase(testDescription: "harness-memory step fails stops uninstall", json: .mootOnly,
                     toml: disabledToml, restores: false, fails: true, removalRuns: 0, capturedToml: nil,
                     jsonAfter: .unchanged, tomlAfter: disabledToml, harness: .claudeMDIsDirectory),
        TeardownCase(testDescription: "harness-memory removed before removal", json: .mootOnly,
                     toml: disabledToml, restores: false, fails: false, removalRuns: 1,
                     capturedToml: disabledToml, jsonAfter: .unchanged, tomlAfter: disabledToml,
                     harness: .enabledHook, hookAtRemoval: false),
        TeardownCase(testDescription: "unparsable settings.json stops uninstall", json: .mootOnly,
                     toml: disabledToml, restores: false, fails: true, removalRuns: 0, capturedToml: nil,
                     jsonAfter: .unchanged, tomlAfter: disabledToml, harness: .settingsUnparsable),
        TeardownCase(testDescription: "directory at the hook path stops uninstall and stays", json: .mootOnly,
                     toml: disabledToml, restores: false, fails: true, removalRuns: 0, capturedToml: nil,
                     jsonAfter: .unchanged, tomlAfter: disabledToml, harness: .hookIsDirectory),
    ]

    @Test("restoresCodexMemory", arguments: [
        (String?.none, ["claude-code"], true),
        ("codex", ["codex"], true),
        ("claude-code,codex", ["claude-code", "codex"], true),
        ("claude-code", ["claude-code"], false),
    ])
    func restoresCodexMemory(target: String?, clientIDs: [String], expected: Bool) {
        #expect(UninstallCommand.restoresCodexMemory(target: target, clientIDs: clientIDs) == expected)
    }

    @Test("teardown", arguments: cases)
    func teardown(_ row: TeardownCase) throws {
        let fm = FileManager.default
        let home = fm.temporaryDirectory.appendingPathComponent("uninstall-teardown-\(UUID().uuidString)")
        let jsonURL = home.appendingPathComponent(".mootx01/codex-memory/config.json")
        let tomlURL = home.appendingPathComponent(".codex/config.toml")
        defer {
            try? fm.setAttributes([.posixPermissions: 0o600], ofItemAtPath: tomlURL.path)
            try? fm.removeItem(at: home)
        }
        try fm.createDirectory(at: jsonURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        try fm.createDirectory(at: tomlURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        switch row.json {
        case .garbage:
            try Data("{ not json".utf8).write(to: jsonURL)
        case .mootOnly:
            try CodexMemoryStore.save(CodexMemoryConfiguration(mode: .mootOnly, nativeMemorySnapshot: [
                "features.memories": CodexPriorSetting(existed: true, rawValue: "true"),
                "memories.generate_memories": CodexPriorSetting(existed: false, rawValue: nil),
                "memories.use_memories": CodexPriorSetting(existed: true, rawValue: "true"),
            ]), homeDirectory: home)
        }
        if let toml = row.toml { try Data(toml.utf8).write(to: tomlURL) }
        let jsonBefore = try Data(contentsOf: jsonURL)
        if let mode = row.tomlMode { try fm.setAttributes([.posixPermissions: mode], ofItemAtPath: tomlURL.path) }

        let hookURL = HarnessMemoryPaths.hookScriptURL(homeDirectory: home)
        switch row.harness {
        case .none:
            break
        case .enabledHook:
            try HarnessMemoryHook.install(at: hookURL, binaryPath: "/usr/bin/true")
        case .claudeMDIsDirectory:
            try fm.createDirectory(at: HarnessMemoryPaths.globalCLAUDEMDURL(homeDirectory: home),
                                   withIntermediateDirectories: true)
        case .settingsUnparsable:
            let settingsURL = MootPaths.globalClaudeSettingsURL(homeDirectory: home)
            try fm.createDirectory(at: settingsURL.deletingLastPathComponent(), withIntermediateDirectories: true)
            try Data(#"{"hooks":"#.utf8).write(to: settingsURL)
        case .hookIsDirectory:
            try fm.createDirectory(at: hookURL, withIntermediateDirectories: true)
        }

        var removalRuns = 0
        var captured: String?
        var hookAtRemoval: Bool?
        let result = Result {
            try UninstallCommand.teardown(
                homeDirectory: home, environment: [:], restoresCodexMemory: row.restores,
                removesHarnessMemory: row.removesHarness
            ) {
                removalRuns += 1
                captured = try? String(contentsOf: tomlURL, encoding: .utf8)
                hookAtRemoval = fm.fileExists(atPath: hookURL.path)
            }
        }
        if let expected = row.hookAtRemoval { #expect(hookAtRemoval == expected) }

        if row.toml != nil { try fm.setAttributes([.posixPermissions: 0o600], ofItemAtPath: tomlURL.path) }
        switch result {
        case .success: #expect(!row.fails)
        case .failure(let error): #expect(row.fails && error as? ExitCode == ExitCode.failure)
        }
        #expect(removalRuns == row.removalRuns)
        #expect(captured == row.capturedToml)
        switch row.jsonAfter {
        case .unchanged: #expect(try Data(contentsOf: jsonURL) == jsonBefore)
        case .disabled: #expect(CodexMemoryStore.load(homeDirectory: home)?.enabled == false)
        }
        #expect((try? String(contentsOf: tomlURL, encoding: .utf8)) == row.tomlAfter)
        if row.harness == .hookIsDirectory {
            var isDirectory: ObjCBool = false
            #expect(fm.fileExists(atPath: hookURL.path, isDirectory: &isDirectory) && isDirectory.boolValue)
        }
    }

    @Test("harnessMemoryFailureLine", arguments: [
        (false, false, "  ✗ harness-memory: /h/x: boom; nothing was removed."),
        (true, false, "  ✗ harness-memory: /h/x: boom; ~/.claude/settings.json restored; nothing else was removed."),
        (false, true, "  ✗ harness-memory: /h/x: boom; hook removed; nothing else was removed."),
        (true, true,
         "  ✗ harness-memory: /h/x: boom; ~/.claude/settings.json restored and hook removed; nothing else was removed."),
    ])
    func harnessMemoryFailureLine(settingsRestored: Bool, hookRemoved: Bool, expected: String) {
        let failure = HarnessMemoryUninstall.Failure(
            path: "/h/x", reason: "boom", settingsRestored: settingsRestored, hookRemoved: hookRemoved
        )
        #expect(UninstallCommand.harnessMemoryFailureLine(failure) == expected)
    }
}
