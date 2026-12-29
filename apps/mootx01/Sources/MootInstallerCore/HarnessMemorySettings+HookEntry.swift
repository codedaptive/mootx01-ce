// HarnessMemorySettings+HookEntry.swift
//
// Harness Memory Mode: pure PreToolUse hook-entry merge logic. Overview: HarnessMemoryPaths.swift.

import Foundation

extension HarnessMemorySettings {

    // MARK: - Pure merge logic (internal for tests via @testable import)

    /// Returns true if our hook entry (identified by `commandPath`) is already
    /// present in the settings dictionary's `hooks.PreToolUse` array.
    static func hasHookEntry(in settings: [String: Any], commandPath: String) -> Bool {
        guard let hooks = settings["hooks"] as? [String: Any],
              let preToolUse = hooks["PreToolUse"] as? [[String: Any]] else {
            return false
        }
        return preToolUse.contains { group in
            guard let innerHooks = group["hooks"] as? [[String: Any]] else { return false }
            return innerHooks.contains { $0["command"] as? String == commandPath }
        }
    }

    /// Return a new settings dictionary with our dedicated matcher-group appended
    /// to `hooks.PreToolUse`. Hook entry shape per Claude Code documentation
    /// matcher is a pipe-separated string of exact tool names.
    static func addHookEntry(to root: [String: Any], commandPath: String) -> [String: Any] {
        var result = root
        var hooks = root["hooks"] as? [String: Any] ?? [:]
        var preToolUse = hooks["PreToolUse"] as? [[String: Any]] ?? []

        // Our dedicated matcher-group. Identified on removal by the command path.
        let entry: [String: Any] = [
            "matcher": "Write|Edit|MultiEdit",
            "hooks": [
                ["type": "command", "command": commandPath] as [String: Any]
            ]
        ]
        preToolUse.append(entry)
        hooks["PreToolUse"] = preToolUse
        result["hooks"] = hooks
        return result
    }

    /// Return a new settings dictionary with our matcher-group removed from
    /// `hooks.PreToolUse`. Other groups — including any groups we didn't add —
    /// are preserved exactly. Cleans up empty `PreToolUse` and `hooks` keys.
    static func removeHookEntry(from root: [String: Any], commandPath: String) -> [String: Any] {
        var result = root
        guard var hooks = root["hooks"] as? [String: Any],
              var preToolUse = hooks["PreToolUse"] as? [[String: Any]] else {
            return root
        }

        preToolUse = preToolUse.filter { group in
            guard let innerHooks = group["hooks"] as? [[String: Any]] else { return true }
            // A group is "ours" when it contains our command. If it also contains
            // other commands (unlikely but possible for a manually-edited file),
            // we still remove the whole group — the discriminating signal is the
            // hook command path, not the matcher string.
            return !innerHooks.contains { $0["command"] as? String == commandPath }
        }

        if preToolUse.isEmpty {
            hooks.removeValue(forKey: "PreToolUse")
        } else {
            hooks["PreToolUse"] = preToolUse
        }

        if hooks.isEmpty {
            result.removeValue(forKey: "hooks")
        } else {
            result["hooks"] = hooks
        }
        return result
    }
}
