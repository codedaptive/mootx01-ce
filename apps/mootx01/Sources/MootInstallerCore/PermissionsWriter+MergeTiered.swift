// PermissionsWriter+MergeTiered.swift
//
// The tiered default write: adds each tool's entries to allow, ask or deny.

import Foundation

extension PermissionsWriter {
    /// Merge tool entries into `permissions.allow` / `.ask` / `.deny` by tier.
    ///
    /// A tool the user already placed in ANY of the three lists is left
    /// exactly where it is — the user's decision outranks our default. This
    /// function only ever ADDS; it never moves an entry that already exists.
    ///
    /// Writes an entry under BOTH `mcpPrefix` and `pluginMcpPrefix` for each
    /// tool (see PermissionsWriter.swift's header) — a rule under only one namespace matches
    /// zero calls made through the other Claude Code connection.
    ///
    /// **A placement under either namespace binds its twin.** The two
    /// prefixes are two addresses for one capability, not two capabilities.
    /// So when a tool is absent under one prefix but present under the
    /// other, the entry added here INHERITS the sibling's tier rather than
    /// falling back to `classify`. Where the namespaces disagree (the user
    /// edited one, an older install wrote the other), the MOST RESTRICTIVE
    /// tier found wins for the newly added entry only: `deny` > `ask` >
    /// `allow`. Only when neither namespace carries the tool at all does
    /// `classify` decide.
    ///
    /// Backfilling at the classifier default instead would bypass a user's
    /// `deny`: someone who denies `mcp__mootx01__moot_memory_get` would get
    /// `mcp__plugin_mootx01_memory__moot_memory_get` added to `allow` on
    /// the next install or upgrade, because that exact string is "genuinely
    /// absent". A deny is a decision about a capability, not about a string
    /// prefix the user has never seen and cannot be expected to know exists.
    ///
    /// The sibling's tier is read from the settings file as it stands on
    /// entry, which at every production call site is AFTER `migrateTiers`
    /// has run (`InstallCommand` and `UpgradeCommand` run
    /// the two passes in that order). Inheritance therefore reads a tier
    /// that has already left `ask` for the current default where it changed,
    /// never a stale `ask`. The lookup is also computed once per tool, before
    /// either namespace entry is appended, so the order in which this run
    /// writes the two prefixes cannot change the result.
    ///
    /// Returns the number of entries added per tier (both namespaces
    /// combined — a fresh install adds 2 entries per tool).
    ///
    /// - Parameters:
    ///   - settingsURL: path to the `settings.json` file.
    ///   - toolNames: bare tool names from the live server surface.
    @discardableResult
    public static func mergeTiered(
        into settingsURL: URL,
        toolNames: [String]
    ) throws -> (allow: Int, ask: Int, deny: Int) {
        var root = try readSettings(at: settingsURL)
        var permissions = root["permissions"] as? [String: Any] ?? [:]
        var allow = permissions["allow"] as? [String] ?? []
        var ask = permissions["ask"] as? [String] ?? []
        var deny = permissions["deny"] as? [String] ?? []

        // The user's existing placement (any tier) wins over our default —
        // and WHERE each existing entry sits is load-bearing, not just
        // whether it exists, because an absent entry inherits its twin's
        // tier. An entry cannot legitimately appear in more than one tier
        // (this function never duplicates); if it somehow does, the first
        // tier found wins, matching `migrateTiers`' reverse index.
        var existingTier: [String: Tier] = [:]
        for (tier, list) in [(Tier.allow, allow), (Tier.ask, ask), (Tier.deny, deny)] {
            for entry in list where existingTier[entry] == nil {
                existingTier[entry] = tier
            }
        }

        var added = (allow: 0, ask: 0, deny: 0)
        for tool in authorizedToolNames(from: toolNames) {
            // Computed from the pre-existing state, once per tool and before
            // either entry is appended. Scanning every READ prefix (current
            // namespaces plus the legacy plugin prefix) rather than only
            // "the other one" is equivalent here and stays correct if a
            // third namespace is ever added: a prefix whose entry is absent
            // contributes nothing, and one whose entry is present is exactly
            // a sibling to inherit from. The legacy prefix is read-only here
            // — it can supply an inherited tier but is never a write target
            // in the loop below, which iterates `allPrefixes` only.
            let inherited = allReadPrefixes
                .compactMap { existingTier["\($0)\(tool)"] }
                .max { $0.restrictiveness < $1.restrictiveness }
            let tier = inherited ?? classify(tool)
            for prefix in allPrefixes {
                let entry = "\(prefix)\(tool)"
                guard existingTier[entry] == nil else { continue }
                switch tier {
                case .allow: allow.append(entry); added.allow += 1
                case .ask:   ask.append(entry);   added.ask += 1
                case .deny:  deny.append(entry);  added.deny += 1
                }
            }
        }

        permissions["allow"] = allow
        permissions["ask"] = ask
        permissions["deny"] = deny
        root["permissions"] = permissions
        try writeSettings(root, to: settingsURL)
        return added
    }
}
