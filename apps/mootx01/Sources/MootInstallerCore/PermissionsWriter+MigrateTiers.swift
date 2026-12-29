// PermissionsWriter+MigrateTiers.swift
//
// The migration pass that moves existing `ask` entries onto the current default.

import Foundation

extension PermissionsWriter {
    /// Move existing `ask` entries for OUR tools onto `classify`'s current
    /// default when it differs — the migration pass that lets an install from
    /// before a tiering change converge, instead of
    /// fossilizing whatever tiering shipped at install time. `mergeTiered` alone cannot
    /// do this: it only ADDS an entry when none of the three tiers already contain it, so
    /// it never
    /// revisits an entry that is already present somewhere, however stale
    /// its tier.
    ///
    /// Two hard rules, both non-negotiable:
    ///   1. **Only `ask` moves** (`migrationTarget`). An entry in `ask`
    ///      moves to `classify`'s current tier when that differs (an ask
    ///      for one of `allowedMutationTools` moves to `allow`). An entry
    ///      in `allow` or `deny`, whether the user put it there or an
    ///      earlier install did, is never moved, whatever `classify` says
    ///      now: a migration never tightens an existing allow grant and
    ///      never loosens a deny, because that placement outranks a later
    ///      default. This mirrors `mergeTiered`'s "user's placement
    ///      outranks our default" contract.
    ///   2. **Foreign entries are untouched.** An entry for a tool NOT in
    ///      `toolNames` — a different MCP server's rule, a non-MCP Claude
    ///      Code permission like `Bash(ls:*)`, or (after prefix-stripping)
    ///      anything that doesn't match one of our two namespaces at all —
    ///      is never inspected or moved in either direction.
    ///
    /// Applies to both namespace prefixes independently. This function
    /// never CREATES an entry that doesn't already exist in some tier —
    /// that remains `mergeTiered`'s job. Callers should run this BEFORE
    /// `mergeTiered` so the two passes compose: migrate what is already
    /// present into its correct tier, then add whatever is still missing
    /// under the current default.
    ///
    /// - Parameters:
    ///   - settingsURL: path to the `settings.json` file.
    ///   - toolNames: bare tool names from the live server surface.
    /// - Returns: the number of entries moved into a different tier.
    @discardableResult
    public static func migrateTiers(
        at settingsURL: URL,
        toolNames: [String]
    ) throws -> Int {
        var root = try readSettings(at: settingsURL)
        var permissions = root["permissions"] as? [String: Any] ?? [:]
        var lists: [Tier: [String]] = [
            .allow: permissions["allow"] as? [String] ?? [],
            .ask: permissions["ask"] as? [String] ?? [],
            .deny: permissions["deny"] as? [String] ?? [],
        ]

        // Reverse index: entry string -> the tier currently holding it. An
        // entry cannot legitimately appear in more than one tier
        // (mergeTiered never duplicates); if it somehow does, the first
        // tier found wins — resolving that inconsistency is not this
        // function's job.
        var currentTier: [String: Tier] = [:]
        for (tier, list) in lists {
            for entry in list where currentTier[entry] == nil {
                currentTier[entry] = tier
            }
        }

        // Rule 2 (foreign entries untouched) is structural, not a filter
        // step: this loop only ever builds candidate keys from `toolNames`
        // (our own tools) under our own two prefixes, so an entry for a
        // foreign tool, or a non-MCP permission string, is never a
        // candidate key and is never inspected, let alone moved.
        var moved = 0
        for tool in authorizedToolNames(from: toolNames) {
            let classified = classify(tool)
            for prefix in allPrefixes {
                let entry = "\(prefix)\(tool)"
                // Rule 1: absent entries are mergeTiered's job; allow and deny
                // entries stay where they are. An ask entry converges onto the
                // shipped tier: ask→allow happens only for allow-class tools
                // (reads, additive writes and allowedMutationTools); any other
                // mutation or destructive tool classifies as ask or deny, so
                // its ask is never loosened.
                guard let existingTier = currentTier[entry],
                      let targetTier = migrationTarget(current: existingTier, classified: classified)
                else { continue }
                lists[existingTier]?.removeAll { $0 == entry }
                lists[targetTier, default: []].append(entry)
                currentTier[entry] = targetTier
                moved += 1
            }
        }

        guard moved > 0 else { return 0 }
        permissions["allow"] = lists[.allow] ?? []
        permissions["ask"] = lists[.ask] ?? []
        permissions["deny"] = lists[.deny] ?? []
        root["permissions"] = permissions
        try writeSettings(root, to: settingsURL)
        return moved
    }
}
