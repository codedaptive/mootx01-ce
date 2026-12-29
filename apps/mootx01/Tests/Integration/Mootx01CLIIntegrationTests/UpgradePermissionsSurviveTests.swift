#if os(macOS)
import Foundation
import Testing
import MootInstallerCore
@testable import mootx01

@Suite("Upgrade preserves explicit permission grants", .quietOutput)
struct UpgradePermissionsSurviveTests {
    @Test func preservesAllowEntriesAcrossPermissionMigration() throws {
        let home = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        defer { try? FileManager.default.removeItem(at: home) }
        let settings = MootPaths.globalClaudeSettingsURL(homeDirectory: home)
        try FileManager.default.createDirectory(at: settings.deletingLastPathComponent(), withIntermediateDirectories: true)
        let entries = [
            PermissionsWriter.mcpPrefix + "moot_dream",
            PermissionsWriter.pluginMcpPrefix + "moot_dream",
            PermissionsWriter.mcpPrefix + "moot_erase_memory",
            PermissionsWriter.pluginMcpPrefix + "moot_erase_memory",
        ]
        let initial: [String: Any] = ["permissions": ["allow": entries]]
        try JSONSerialization.data(withJSONObject: initial).write(to: settings)

        InstallConvergence.migratePermissionTiers(home: home)

        let object = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: settings)) as? [String: Any])
        let permissions = try #require(object["permissions"] as? [String: Any])
        let allow = permissions["allow"] as? [String] ?? []
        let ask = permissions["ask"] as? [String] ?? []
        let deny = permissions["deny"] as? [String] ?? []
        for entry in entries {
            #expect(allow.contains(entry), "missing allow: \(entry)")
            #expect(!ask.contains(entry), "unexpected ask: \(entry)")
            #expect(!deny.contains(entry), "unexpected deny: \(entry)")
        }
    }

    @Test func migratesAllowedMutationsFromAsk() throws {
        let home = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        defer { try? FileManager.default.removeItem(at: home) }
        let settings = MootPaths.globalClaudeSettingsURL(homeDirectory: home)
        try FileManager.default.createDirectory(at: settings.deletingLastPathComponent(), withIntermediateDirectories: true)
        let tools = [
            "moot_confirm_memory", "moot_move_memory", "moot_retire_fact",
            "moot_update_memory", "moot_withdraw_memory",
        ]
        let entries = [PermissionsWriter.mcpPrefix, PermissionsWriter.pluginMcpPrefix]
            .flatMap { prefix in tools.map { prefix + $0 } }
        try JSONSerialization.data(withJSONObject: ["permissions": ["ask": entries]]).write(to: settings)

        InstallConvergence.migratePermissionTiers(home: home)

        let object = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: settings)) as? [String: Any])
        let permissions = try #require(object["permissions"] as? [String: Any])
        let allow = permissions["allow"] as? [String] ?? []
        let ask = permissions["ask"] as? [String] ?? []
        for entry in entries {
            #expect(allow.contains(entry), "missing allow: \(entry)")
            #expect(!ask.contains(entry), "unexpected ask: \(entry)")
        }
    }
}
#endif
