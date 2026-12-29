// HarnessMemorySettingsTests+HookEntry.swift
//
// HarnessMemorySettings hook entries: hasHookEntry, addHookEntry, removeHookEntry.
// Part of the Harness Memory Mode tests; the suite is declared in HarnessMemorySettingsTests.swift.

import Testing
import Foundation
@testable import MootInstallerCore

extension HarnessMemorySettingsTests {

    // MARK: Hook presence detection

    @Test("hasHookEntry returns false when hooks key absent")
    func hookAbsent() {
        let settings: [String: Any] = [:]
        #expect(!HarnessMemorySettings.hasHookEntry(in: settings, commandPath: "/foo/bar.sh"))
    }

    @Test("hasHookEntry returns false when PreToolUse absent")
    func preToolUseAbsent() {
        let settings: [String: Any] = ["hooks": [:] as [String: Any]]
        #expect(!HarnessMemorySettings.hasHookEntry(in: settings, commandPath: "/foo/bar.sh"))
    }

    @Test("hasHookEntry returns true when our command is present")
    func hookPresent() {
        let settings: [String: Any] = [
            "hooks": [
                "PreToolUse": [
                    [
                        "matcher": "Write|Edit|MultiEdit",
                        "hooks": [["type": "command", "command": "/foo/bar.sh"] as [String: Any]]
                    ] as [String: Any]
                ]
            ] as [String: Any]
        ]
        #expect(HarnessMemorySettings.hasHookEntry(in: settings, commandPath: "/foo/bar.sh"))
    }

    @Test("hasHookEntry returns false when a different command is present")
    func hookDifferentCommand() {
        let settings: [String: Any] = [
            "hooks": [
                "PreToolUse": [
                    [
                        "matcher": "Write",
                        "hooks": [["type": "command", "command": "/other/hook.sh"] as [String: Any]]
                    ] as [String: Any]
                ]
            ] as [String: Any]
        ]
        #expect(!HarnessMemorySettings.hasHookEntry(in: settings, commandPath: "/foo/bar.sh"))
    }

    // MARK: Add hook entry

    @Test("addHookEntry appends a new matcher-group")
    func addHookEntry() {
        let root = HarnessMemorySettings.addHookEntry(to: [:], commandPath: "/my/hook.sh")
        #expect(HarnessMemorySettings.hasHookEntry(in: root, commandPath: "/my/hook.sh"))
        // Must not clobber an existing unrelated group.
        let withExisting: [String: Any] = [
            "hooks": [
                "PreToolUse": [
                    [
                        "matcher": "Bash",
                        "hooks": [["type": "command", "command": "/other.sh"] as [String: Any]]
                    ] as [String: Any]
                ]
            ] as [String: Any]
        ]
        let result = HarnessMemorySettings.addHookEntry(to: withExisting, commandPath: "/my/hook.sh")
        // Both hooks must be present.
        let hooks = (result["hooks"] as? [String: Any])?["PreToolUse"] as? [[String: Any]] ?? []
        #expect(hooks.count == 2)
    }

    // MARK: Remove hook entry

    @Test("removeHookEntry removes our group and leaves others intact")
    func removeHookEntry() {
        let settings: [String: Any] = [
            "hooks": [
                "PreToolUse": [
                    [
                        "matcher": "Write|Edit|MultiEdit",
                        "hooks": [["type": "command", "command": "/our/hook.sh"] as [String: Any]]
                    ] as [String: Any],
                    [
                        "matcher": "Bash",
                        "hooks": [["type": "command", "command": "/other.sh"] as [String: Any]]
                    ] as [String: Any],
                ]
            ] as [String: Any]
        ]
        let result = HarnessMemorySettings.removeHookEntry(from: settings, commandPath: "/our/hook.sh")
        #expect(!HarnessMemorySettings.hasHookEntry(in: result, commandPath: "/our/hook.sh"))
        // Other group must survive.
        let hooks = (result["hooks"] as? [String: Any])?["PreToolUse"] as? [[String: Any]] ?? []
        #expect(hooks.count == 1)
        let remaining = hooks.first?["hooks"] as? [[String: Any]]
        #expect(remaining?.first?["command"] as? String == "/other.sh")
    }

    @Test("removeHookEntry cleans up empty hooks key")
    func removeHookEntryCleanup() {
        var root: [String: Any] = [:]
        root = HarnessMemorySettings.addHookEntry(to: root, commandPath: "/our/hook.sh")
        let result = HarnessMemorySettings.removeHookEntry(from: root, commandPath: "/our/hook.sh")
        #expect(result["hooks"] == nil)
    }
}
