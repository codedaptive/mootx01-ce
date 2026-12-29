// PermissionsWriterTests+TwinInheritance.swift
//
// One behaviour's tests (mergeTiered twin-namespace inheritance), kept together under the small-files test rule.
// A placement under either namespace binds its absent twin.
// Part of the PermissionsWriter tests; the suite is declared in PermissionsWriterTests.swift.

import Testing
import Foundation
import AriaMCP
@testable import MootInstallerCore

extension PermissionsWriterTests {

    // MARK: - mergeTiered — a placement under either namespace binds its twin
    //
    // Matching entries by
    // exact string and backfilling each prefix independently would let a
    // user who denies a tool under the namespace they can see get the other
    // namespace's twin added to `allow` on the next install or upgrade.
    // These pin the inheritance rule that prevents it, in both directions.

    @Test("a deny under the direct namespace binds the absent plugin twin")
    func mergeTieredDenyBindsAbsentPluginTwin() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        // moot_memory_search classifies `allow` (it is a read). The user has
        // denied it under the only namespace they have ever seen. Backfilling
        // the plugin twin at the classifier default would put the SAME
        // capability in `allow` — the bypass this test exists to prevent.
        let existing: [String: Any] = [
            "permissions": ["deny": ["mcp__mootx01__moot_memory_search"]]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        _ = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)

        let perms = try readPermissions(settingsURL)
        let allow = perms["allow"] as? [String] ?? []
        let deny = perms["deny"] as? [String] ?? []
        #expect(deny.contains("mcp__mootx01__moot_memory_search"), "the user's deny must survive untouched")
        #expect(
            deny.contains("mcp__plugin_mootx01_memory__moot_memory_search"),
            "the absent plugin twin must inherit deny — a user cannot place an entry for a namespace they have never seen"
        )
        #expect(
            !allow.contains("mcp__plugin_mootx01_memory__moot_memory_search"),
            "the denied capability must not reappear in allow under the sibling namespace"
        )
    }

    @Test("an ask under the direct namespace binds the absent plugin twin")
    func mergeTieredAskBindsAbsentPluginTwin() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        // Same shape as the deny case, one tier looser: an `ask` the user set
        // is still a decision about the capability, not about a string.
        let existing: [String: Any] = [
            "permissions": ["ask": ["mcp__mootx01__moot_memory_search"]]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        _ = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)

        let perms = try readPermissions(settingsURL)
        let allow = perms["allow"] as? [String] ?? []
        let ask = perms["ask"] as? [String] ?? []
        #expect(ask.contains("mcp__mootx01__moot_memory_search"), "the user's ask must survive untouched")
        #expect(ask.contains("mcp__plugin_mootx01_memory__moot_memory_search"), "the absent plugin twin must inherit ask")
        #expect(!allow.contains("mcp__plugin_mootx01_memory__moot_memory_search"), "must not take classify's allow default")
    }

    @Test("inheritance is symmetric: a plugin-namespace deny binds the absent direct twin")
    func mergeTieredPluginDenyBindsAbsentDirectTwin() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        // The mirror image. Neither prefix is privileged — whichever one
        // carries the user's decision is the one the other inherits from.
        let existing: [String: Any] = [
            "permissions": ["deny": ["mcp__plugin_mootx01_memory__moot_memory_search"]]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        _ = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)

        let perms = try readPermissions(settingsURL)
        let allow = perms["allow"] as? [String] ?? []
        let deny = perms["deny"] as? [String] ?? []
        #expect(deny.contains("mcp__plugin_mootx01_memory__moot_memory_search"), "the user's deny must survive untouched")
        #expect(deny.contains("mcp__mootx01__moot_memory_search"), "the absent direct twin must inherit deny")
        #expect(!allow.contains("mcp__mootx01__moot_memory_search"), "must not take classify's allow default")
    }

    @Test("a legacy plugin-prefix deny binds the absent current plugin twin")
    func mergeTieredLegacyPluginDenyBindsAbsentCurrentPluginTwin() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        // The user denied the tool under the pre-v1.1.0 plugin prefix,
        // and separately allowed it under the direct namespace (an install
        // predating the rename, migrated forward but never re-tiered under
        // the legacy prefix). Reading only `allPrefixes` for inheritance
        // ignores the legacy deny entirely and lets the current plugin twin
        // inherit the direct namespace's `allow` — silently dropping the
        // user's explicit deny. The legacy entry itself is never rewritten
        // (`allReadPrefixes` is read-only); only the current plugin prefix
        // inherits from it.
        let existing: [String: Any] = [
            "permissions": [
                "allow": ["mcp__mootx01__moot_memory_search"],
                "deny": ["mcp__plugin_mootx01_mootx01__moot_memory_search"],
            ]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        _ = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)

        let perms = try readPermissions(settingsURL)
        let allow = perms["allow"] as? [String] ?? []
        let deny = perms["deny"] as? [String] ?? []
        #expect(
            deny.contains("mcp__plugin_mootx01_memory__moot_memory_search"),
            "the current plugin twin must inherit deny from the legacy prefix, not allow from the direct namespace"
        )
        #expect(
            !allow.contains("mcp__plugin_mootx01_memory__moot_memory_search"),
            "the legacy deny must not be bypassed by the direct namespace's allow"
        )
    }

    @Test("siblings that disagree are both left exactly where the user put them")
    func mergeTieredDisagreeingSiblingsAreNeverMoved() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        // One namespace allowed, the other denied. With both entries present
        // there is nothing left to add for this tool, so the observable
        // guarantee is that mergeTiered MOVES NEITHER — inheritance decides
        // the tier of new entries only and is never a licence to re-tier an
        // existing one (that is migrateTiers' job, and deny is sacred there).
        // The most-restrictive tie-break itself is unreachable while there
        // are exactly two namespaces: a disagreement implies both entries
        // exist, so no entry is added to apply it to. It is defensive, and
        // becomes observable only if a third prefix is ever added.
        let existing: [String: Any] = [
            "permissions": [
                "allow": ["mcp__mootx01__moot_memory_search"],
                "deny": ["mcp__plugin_mootx01_memory__moot_memory_search"],
            ]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        _ = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)

        let perms = try readPermissions(settingsURL)
        let allow = perms["allow"] as? [String] ?? []
        let ask = perms["ask"] as? [String] ?? []
        let deny = perms["deny"] as? [String] ?? []
        #expect(allow.contains("mcp__mootx01__moot_memory_search"), "the user's allow must stay put")
        #expect(deny.contains("mcp__plugin_mootx01_memory__moot_memory_search"), "the user's deny must stay put")
        #expect(!deny.contains("mcp__mootx01__moot_memory_search"), "the allowed entry must not be duplicated into deny")
        #expect(!allow.contains("mcp__plugin_mootx01_memory__moot_memory_search"), "the denied entry must not be duplicated into allow")
        #expect(!ask.contains("mcp__mootx01__moot_memory_search") && !ask.contains("mcp__plugin_mootx01_memory__moot_memory_search"))
    }

    @Test("inheritance stays idempotent: a second run adds nothing")
    func mergeTieredInheritanceIsIdempotent() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let existing: [String: Any] = [
            "permissions": ["deny": ["mcp__mootx01__moot_memory_search"]]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        _ = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)
        let before = try readPermissions(settingsURL)

        let second = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)
        #expect(second.allow == 0 && second.ask == 0 && second.deny == 0, "a second run must add nothing")

        let after = try readPermissions(settingsURL)
        for key in ["allow", "ask", "deny"] {
            #expect(
                (before[key] as? [String] ?? []) == (after[key] as? [String] ?? []),
                "\(key) must be byte-identical across runs"
            )
        }
    }
}
