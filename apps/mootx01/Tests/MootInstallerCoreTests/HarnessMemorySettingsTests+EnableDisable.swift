// HarnessMemorySettingsTests+EnableDisable.swift
//
// HarnessMemorySettings file-level enable / disable: round trip, idempotence, backup.
// Part of the Harness Memory Mode tests; the suite is declared in HarnessMemorySettingsTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

extension HarnessMemorySettingsTests {

    // MARK: File-level enable / disable

    @Test("enable writes autoMemoryEnabled:false and hook entry; disable reverses to semantic equality")
    func enableDisableRoundTrip() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let home = dir.appendingPathComponent("home")
        let settingsURL = home.appendingPathComponent(".claude/settings.json")
        try FileManager.default.createDirectory(
            at: home.appendingPathComponent(".claude"), withIntermediateDirectories: true
        )

        // Pre-populate with some existing content so we verify merge, not overwrite.
        let initial: [String: Any] = ["permissions": ["allow": ["mcp__mootx01__moot_ping"]]]
        let initialData = try JSONSerialization.data(withJSONObject: initial, options: .prettyPrinted)
        try initialData.write(to: settingsURL)

        try HarnessMemorySettings.enable(settingsURL: settingsURL, homeDirectory: home)

        // Verify auto-memory disabled and hook present.
        let afterEnable = try HarnessMemorySettings.readSettingsStrict(at: settingsURL)
        #expect(afterEnable[HarnessMemorySettings.autoMemoryKey] as? Bool == false)
        #expect(HarnessMemorySettings.hasHookEntry(
            in: afterEnable,
            commandPath: HarnessMemorySettings.hookCommandPath(homeDirectory: home)
        ))
        // Pre-existing permissions entry must be preserved.
        let perms = afterEnable["permissions"] as? [String: Any]
        let allow = perms?["allow"] as? [String]
        #expect(allow?.contains("mcp__mootx01__moot_ping") == true)

        try HarnessMemorySettings.disable(settingsURL: settingsURL, homeDirectory: home)

        // After disable: auto-memory key gone, hook gone, original content preserved.
        let afterDisable = try HarnessMemorySettings.readSettingsStrict(at: settingsURL)
        #expect(afterDisable[HarnessMemorySettings.autoMemoryKey] == nil)
        #expect(!HarnessMemorySettings.hasHookEntry(
            in: afterDisable,
            commandPath: HarnessMemorySettings.hookCommandPath(homeDirectory: home)
        ))
        let perms2 = afterDisable["permissions"] as? [String: Any]
        let allow2 = perms2?["allow"] as? [String]
        #expect(allow2?.contains("mcp__mootx01__moot_ping") == true)
    }

    @Test("enable is idempotent: second call returns false and does not duplicate hook")
    func enableIdempotent() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let settingsURL = home.appendingPathComponent(".claude/settings.json")
        try FileManager.default.createDirectory(
            at: home.appendingPathComponent(".claude"), withIntermediateDirectories: true
        )

        let changed1 = try HarnessMemorySettings.enable(settingsURL: settingsURL, homeDirectory: home)
        let changed2 = try HarnessMemorySettings.enable(settingsURL: settingsURL, homeDirectory: home)
        #expect(changed1 == true)
        #expect(changed2 == false)

        // Exactly one hook group.
        let root = try HarnessMemorySettings.readSettingsStrict(at: settingsURL)
        let hooks = (root["hooks"] as? [String: Any])?["PreToolUse"] as? [[String: Any]] ?? []
        #expect(hooks.count == 1)
    }

    @Test("disable is idempotent: second call returns false")
    func disableIdempotent() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let settingsURL = home.appendingPathComponent(".claude/settings.json")
        try FileManager.default.createDirectory(
            at: home.appendingPathComponent(".claude"), withIntermediateDirectories: true
        )

        try HarnessMemorySettings.enable(settingsURL: settingsURL, homeDirectory: home)
        let changed1 = try HarnessMemorySettings.disable(settingsURL: settingsURL, homeDirectory: home)
        let changed2 = try HarnessMemorySettings.disable(settingsURL: settingsURL, homeDirectory: home)
        #expect(changed1 == true)
        #expect(changed2 == false)
    }

    @Test("enable copies settings.json once to settings.json.mootx01-bak-YYYYMMDD-HHMMSS; an unchanged rerun copies nothing")
    func enableCreatesBackup() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let claudeDir = home.appendingPathComponent(".claude")
        let settingsURL = claudeDir.appendingPathComponent("settings.json")
        try FileManager.default.createDirectory(at: claudeDir, withIntermediateDirectories: true)
        let original = Data("{\"existing\": true}".utf8)
        try original.write(to: settingsURL)
        try HarnessMemorySettings.enable(settingsURL: settingsURL, homeDirectory: home)
        let prefix = "settings.json.mootx01-bak-"
        let backups = try FileManager.default.contentsOfDirectory(atPath: claudeDir.path)
            .filter { $0.hasPrefix(prefix) }
        #expect(backups.count == 1)
        let suffix = Array(backups.first?.dropFirst(prefix.count) ?? "")
        #expect(suffix.count == 15 && suffix.enumerated().allSatisfy { $0.offset == 8 ? $0.element == "-" : $0.element.isASCII && $0.element.isNumber })
        #expect(try Data(contentsOf: claudeDir.appendingPathComponent(backups.first ?? "")) == original)

        let enabled = try Data(contentsOf: settingsURL)
        #expect(try HarnessMemorySettings.enable(settingsURL: settingsURL, homeDirectory: home) == false)
        #expect(try Data(contentsOf: settingsURL) == enabled)
        #expect(try FileManager.default.contentsOfDirectory(atPath: claudeDir.path)
            .filter { $0.hasPrefix(prefix) }.count == 1)
    }

    @Test("enable on a settings.json that is not JSON throws and leaves the file as it is")
    func enableMalformedThrows() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let claudeDir = home.appendingPathComponent(".claude")
        let settingsURL = claudeDir.appendingPathComponent("settings.json")
        try FileManager.default.createDirectory(at: claudeDir, withIntermediateDirectories: true)
        let original = Data("{\"hooks\":".utf8)
        try original.write(to: settingsURL)
        #expect(throws: HarnessMemorySettingsParseError.self) {
            try HarnessMemorySettings.enable(settingsURL: settingsURL, homeDirectory: home)
        }
        #expect(try Data(contentsOf: settingsURL) == original)
        #expect(try FileManager.default.contentsOfDirectory(atPath: claudeDir.path)
            .filter { $0.contains("mootx01-bak") }.isEmpty)
    }

    @Test("disable backs up settings.json once, with the bytes before disable")
    func disableCreatesBackup() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let claudeDir = home.appendingPathComponent(".claude")
        let settingsURL = claudeDir.appendingPathComponent("settings.json")
        try FileManager.default.createDirectory(at: claudeDir, withIntermediateDirectories: true)
        let before = Data(#"{"autoMemoryEnabled":false,"keep":1}"#.utf8)
        try before.write(to: settingsURL)

        try HarnessMemorySettings.disable(settingsURL: settingsURL, homeDirectory: home)

        let backups = try FileManager.default.contentsOfDirectory(atPath: claudeDir.path)
            .filter { $0.contains("mootx01-bak") }
        #expect(backups.count == 1)
        let backup = try #require(backups.first)
        #expect(try Data(contentsOf: claudeDir.appendingPathComponent(backup)) == before)
    }

    @Test("disable is a clean no-op when settings.json does not exist")
    func disableNoopWhenAbsent() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let home = dir.appendingPathComponent("home")
        let settingsURL = home.appendingPathComponent(".claude/settings.json")

        let changed = try HarnessMemorySettings.disable(settingsURL: settingsURL, homeDirectory: home)
        #expect(changed == false)
    }
}
