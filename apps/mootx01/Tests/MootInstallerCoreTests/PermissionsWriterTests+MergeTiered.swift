// PermissionsWriterTests+MergeTiered.swift
//
// mergeTiered, the install default, under both namespaces.
// Part of the PermissionsWriter tests; the suite is declared in PermissionsWriterTests.swift.

import Testing
import Foundation
import AriaMCP
@testable import MootInstallerCore

extension PermissionsWriterTests {

    // MARK: - mergeTiered (the install default) — both namespaces

    @Test("mergeTiered writes each tool into its tier, under BOTH namespace prefixes")
    func mergeTieredWritesTiers() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let settingsURL = dir.appendingPathComponent("settings.json")
        let allowedMutations = [
            "moot_confirm_memory", "moot_move_memory", "moot_retire_fact",
            "moot_update_memory", "moot_withdraw_memory",
        ]
        let added = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames + allowedMutations)
        // 10 allow + 1 ask + 1 deny tools, x2 for the two namespace prefixes.
        #expect(added.allow == 20 && added.ask == 2 && added.deny == 2)

        let perms = try readPermissions(settingsURL)
        let allow = perms["allow"] as? [String] ?? []
        let ask = perms["ask"] as? [String] ?? []
        let deny = perms["deny"] as? [String] ?? []
        #expect(allow.contains("mcp__mootx01__moot_estate_ping"))
        #expect(allow.contains("mcp__plugin_mootx01_memory__moot_estate_ping"))
        #expect(ask.contains("mcp__mootx01__moot_dream"))
        #expect(ask.contains("mcp__plugin_mootx01_memory__moot_dream"))
        #expect(deny.contains("mcp__mootx01__moot_erase_memory"))
        #expect(deny.contains("mcp__plugin_mootx01_memory__moot_erase_memory"))
        for tool in allowedMutations {
            for prefix in [PermissionsWriter.mcpPrefix, PermissionsWriter.pluginMcpPrefix] {
                let entry = prefix + tool
                #expect(allow.contains(entry), "missing allow: \(entry)")
                #expect(!ask.contains(entry), "unexpected ask: \(entry)")
            }
        }
    }

    @Test("mergeTiered is idempotent")
    func mergeTieredIdempotent() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let settingsURL = dir.appendingPathComponent("settings.json")
        _ = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)
        let second = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)
        #expect(second.allow == 0 && second.ask == 0 && second.deny == 0)

        let perms = try readPermissions(settingsURL)
        #expect((perms["allow"] as? [String])?.count == 10)
        #expect((perms["ask"] as? [String])?.count == 2)
        #expect((perms["deny"] as? [String])?.count == 2)
    }

    @Test("mergeTiered respects the user's existing placement over our default, per namespace")
    func mergeTieredRespectsUserPlacement() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        // The user already allowed a tool we default to ask, and already
        // allowed one we default to deny — but ONLY under the direct
        // namespace. Their placement must survive for that exact entry, and
        // the absent plugin-namespace twin now INHERITS that placement
        // rather than taking the classifier default: the two prefixes are
        // two addresses for one capability, so a tier set under either binds
        // the other (see mergeTiered's doc comment).
        let existing: [String: Any] = [
            "permissions": ["allow": [
                "mcp__mootx01__moot_dream",
                "mcp__mootx01__moot_erase_memory",
            ]]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        _ = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)

        let perms = try readPermissions(settingsURL)
        let allow = perms["allow"] as? [String] ?? []
        let ask = perms["ask"] as? [String] ?? []
        let deny = perms["deny"] as? [String] ?? []
        #expect(allow.contains("mcp__mootx01__moot_dream"), "user's direct-namespace allow must survive")
        #expect(allow.contains("mcp__mootx01__moot_erase_memory"), "user's direct-namespace allow must survive even for deny-default tools")
        #expect(!ask.contains("mcp__mootx01__moot_dream"), "must not duplicate the direct entry into ask")
        #expect(!deny.contains("mcp__mootx01__moot_erase_memory"), "must not duplicate the direct entry into deny")
        // The plugin-namespace twin was absent — it inherits the sibling's
        // tier (allow), NOT classify's default (ask / deny respectively).
        #expect(allow.contains("mcp__plugin_mootx01_memory__moot_dream"), "absent plugin twin must inherit the sibling's allow, not classify's ask")
        #expect(!ask.contains("mcp__plugin_mootx01_memory__moot_dream"), "absent plugin twin must not take the classifier default")
        #expect(allow.contains("mcp__plugin_mootx01_memory__moot_erase_memory"), "absent plugin twin must inherit the sibling's allow, not classify's deny")
        #expect(!deny.contains("mcp__plugin_mootx01_memory__moot_erase_memory"), "absent plugin twin must not take the classifier default")
    }
}
