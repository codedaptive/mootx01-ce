// One behaviour's tests (PermissionsWriter.migrateTiers), kept together under the small-files test rule.

import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Permissions migration files")
struct PermissionsWriterMigrateTiersTests {
    /// Fixture surface exercising all three tiers under the current classification.
    private let toolNames = [
        "moot_estate_ping",      // allow (read/diagnostic)
        "moot_estate_status",    // allow (read/diagnostic)
        "moot_list_lenses",      // allow (read/pure listing)
        "moot_memory_search",    // allow (read)
        "moot_file_memory",      // allow (additive-unconfirmed write)
        "moot_dream",  // ask (mutation of existing state)
        "moot_erase_memory",     // deny (destructive)
    ]

    // MARK: - migrateTiers (existing installs converging on a new default)

    @Test("migrateTiers converges an old all-ask-tiered fixture onto the current default")
    func migrateTiersConvergesOldTiering() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        // A read and an additive write in ask both belong in allow.
        let old: [String: Any] = [
            "permissions": [
                "allow": ["mcp__mootx01__moot_estate_ping", "mcp__plugin_mootx01_memory__moot_estate_ping"],
                "ask": [
                    "mcp__mootx01__moot_memory_search", "mcp__plugin_mootx01_memory__moot_memory_search",
                    "mcp__mootx01__moot_file_memory", "mcp__plugin_mootx01_memory__moot_file_memory",
                    "mcp__mootx01__moot_dream", "mcp__plugin_mootx01_memory__moot_dream",
                ],
                "deny": ["mcp__mootx01__moot_erase_memory", "mcp__plugin_mootx01_memory__moot_erase_memory"],
            ]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: old).write(to: settingsURL)

        let moved = try PermissionsWriter.migrateTiers(at: settingsURL, toolNames: toolNames)
        // moot_memory_search and moot_file_memory move ask -> allow, both namespaces = 4.
        #expect(moved == 4, "expected 4 entries moved (2 tools x 2 namespaces); got \(moved)")

        let perms = try readPermissions(settingsURL)
        let allow = perms["allow"] as? [String] ?? []
        let ask = perms["ask"] as? [String] ?? []
        let deny = perms["deny"] as? [String] ?? []
        #expect(allow.contains("mcp__mootx01__moot_memory_search"))
        #expect(allow.contains("mcp__plugin_mootx01_memory__moot_memory_search"))
        #expect(allow.contains("mcp__mootx01__moot_file_memory"))
        #expect(allow.contains("mcp__plugin_mootx01_memory__moot_file_memory"))
        // The ask-tier mutation and the destructive tool are untouched.
        #expect(ask.contains("mcp__mootx01__moot_dream"), "an ask-tier mutation must stay in ask")
        #expect(deny.contains("mcp__mootx01__moot_erase_memory"), "deny must be unaffected when it already matches the default")
        // No duplicates left behind in the old tier.
        #expect(!ask.contains("mcp__mootx01__moot_memory_search"))
        #expect(!ask.contains("mcp__mootx01__moot_file_memory"))

        // Idempotent: running again moves nothing further.
        let second = try PermissionsWriter.migrateTiers(at: settingsURL, toolNames: toolNames)
        #expect(second == 0)
    }

    @Test("migrateTiers never loosens a user-set ask on a tool that classifies as ask or deny")
    func migrateTiersPreservesMutationAsk() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        // These mutations default to ask; the destructive tool defaults to deny.
        // None of them may move from ask to allow.
        let existing: [String: Any] = [
            "permissions": [
                "ask": [
                    "mcp__mootx01__moot_dream",
                    "mcp__mootx01__moot_reclassify_fdc",
                    "mcp__mootx01__moot_erase_memory",
                ]
            ]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        _ = try PermissionsWriter.migrateTiers(at: settingsURL, toolNames: toolNames + ["moot_reclassify_fdc"])

        let perms = try readPermissions(settingsURL)
        let allow = perms["allow"] as? [String] ?? []
        let ask = perms["ask"] as? [String] ?? []
        #expect(!allow.contains("mcp__mootx01__moot_dream"), "mutation ask must never loosen to allow")
        #expect(!allow.contains("mcp__mootx01__moot_reclassify_fdc"), "mutation ask must never loosen to allow")
        #expect(!allow.contains("mcp__mootx01__moot_erase_memory"), "destructive ask must never loosen to allow")
        #expect(ask.contains("mcp__mootx01__moot_dream"))
        #expect(ask.contains("mcp__mootx01__moot_reclassify_fdc"))
    }

    @Test("migrateTiers never moves an entry the user placed in deny (deny is sacred)")
    func migrateTiersPreservesUserDeny() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        // The user explicitly denied a tool that defaults to allow (a read)
        // — an unusual but legitimate restriction. Migration must NOT
        // "helpfully" move it back to allow.
        let existing: [String: Any] = [
            "permissions": ["deny": ["mcp__mootx01__moot_memory_search"]]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        let moved = try PermissionsWriter.migrateTiers(at: settingsURL, toolNames: toolNames)
        #expect(moved == 0, "an entry already in deny must never be migrated")

        let perms = try readPermissions(settingsURL)
        let deny = perms["deny"] as? [String] ?? []
        #expect(deny.contains("mcp__mootx01__moot_memory_search"), "user's explicit deny must survive migration untouched")
    }

    @Test("migrateTiers never touches a foreign (non-moot) entry")
    func migrateTiersLeavesForeignEntriesAlone() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let existing: [String: Any] = [
            "permissions": [
                "allow": ["Bash(ls:*)", "mcp__other_server__some_tool"],
                "ask": ["mcp__mootx01__moot_memory_search"], // ours, stale tier — SHOULD move
            ]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        let moved = try PermissionsWriter.migrateTiers(at: settingsURL, toolNames: toolNames)
        #expect(moved == 1, "only our own stale-tiered entry moves")

        let perms = try readPermissions(settingsURL)
        let allow = perms["allow"] as? [String] ?? []
        #expect(allow.contains("Bash(ls:*)"), "a non-MCP Claude Code permission must be untouched")
        #expect(allow.contains("mcp__other_server__some_tool"), "a different MCP server's rule must be untouched")
        #expect(allow.contains("mcp__mootx01__moot_memory_search"), "our own stale entry must have moved to allow")
    }

    @Test("migrateTiers does not create entries that were never present, and never writes when nothing moves")
    func migrateTiersDoesNotCreateMissingEntries() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let settingsURL = dir.appendingPathComponent("settings.json")
        // No settings.json exists yet — no entries of ours exist at all.
        let moved = try PermissionsWriter.migrateTiers(at: settingsURL, toolNames: toolNames)
        #expect(moved == 0)
        // Nothing to migrate means nothing to write — the file must not
        // spring into existence as a side effect of a no-op migration.
        #expect(!FileManager.default.fileExists(atPath: settingsURL.path),
                "migrateTiers must not create settings.json when there is nothing to move")
    }

    private func readPermissions(_ settingsURL: URL) throws -> [String: Any] {
        let data = try Data(contentsOf: settingsURL)
        let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        return obj?["permissions"] as? [String: Any] ?? [:]
    }

    private func makeSandboxDir() throws -> URL {
        let tmp = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("permwriter-test-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        return tmp
    }

    private func cleanupSandbox(_ url: URL) {
        try? FileManager.default.removeItem(at: url)
    }
}
