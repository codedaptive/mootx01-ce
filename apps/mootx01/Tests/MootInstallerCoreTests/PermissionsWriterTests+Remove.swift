// PermissionsWriterTests+Remove.swift
//
// Prefix-based remove under both namespaces.
// Part of the PermissionsWriter tests; the suite is declared in PermissionsWriterTests.swift.

import Testing
import Foundation
import AriaMCP
@testable import MootInstallerCore

extension PermissionsWriterTests {

    // MARK: - remove — both namespaces

    @Test("remove strips both namespace prefixes' entries from all three tiers")
    func removeStripsAllTiers() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let settingsURL = dir.appendingPathComponent("settings.json")
        _ = try PermissionsWriter.mergeTiered(into: settingsURL, toolNames: toolNames)
        try PermissionsWriter.remove(from: settingsURL)

        let data = try Data(contentsOf: settingsURL)
        let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let perms = obj?["permissions"] as? [String: Any] ?? [:]
        for key in ["allow", "ask", "deny"] {
            let list = perms[key] as? [String] ?? []
            #expect(!list.contains { $0.hasPrefix("mcp__mootx01__") }, "\(key) must hold no direct-namespace entries")
            #expect(!list.contains { $0.hasPrefix("mcp__plugin_mootx01_memory__") }, "\(key) must hold no plugin-namespace entries")
        }
    }

    @Test("remove is prefix-based: cleans renamed/stale tools too, in both namespaces")
    func removeCleansStaleNames() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        // A granted tool name that has since been renamed must still be
        // removed — removal keys on the prefix, not a name list. Covers both
        // namespaces.
        let existing: [String: Any] = [
            "permissions": ["allow": [
                "mcp__mootx01__moot_capture_drawer",
                "mcp__plugin_mootx01_memory__moot_capture_drawer",
                "mcp__other__tool",
            ]]
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        try PermissionsWriter.remove(from: settingsURL)

        let data = try Data(contentsOf: settingsURL)
        let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let allow = (obj?["permissions"] as? [String: Any])?["allow"] as? [String] ?? []
        #expect(allow.contains("mcp__other__tool"), "non-ARIA entry must be preserved")
        #expect(!allow.contains("mcp__mootx01__moot_capture_drawer"), "stale direct-namespace entry must be removed")
        #expect(!allow.contains("mcp__plugin_mootx01_memory__moot_capture_drawer"), "stale plugin-namespace entry must be removed")
    }

    @Test("remove is a no-op when settings.json does not exist")
    func removeNoOpWhenAbsent() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let settingsURL = dir.appendingPathComponent("nonexistent.json")
        try PermissionsWriter.remove(from: settingsURL)
        #expect(!FileManager.default.fileExists(atPath: settingsURL.path))
    }

    @Test("remove refuses a settings file that is not a JSON object; blank is empty", arguments: [
        (#"{"hooks":"#, true),
        (" \n\t", false),
    ])
    func removeUnparsable(body: String, refuses: Bool) throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let settingsURL = dir.appendingPathComponent("settings.json")
        try Data(body.utf8).write(to: settingsURL)

        if refuses {
            let error = #expect(throws: InstallerError.self) {
                try PermissionsWriter.remove(from: settingsURL)
            }
            guard case let .malformedConfig(path, detail) = error else {
                Issue.record("expected malformedConfig, got \(String(describing: error))")
                return
            }
            #expect(path == settingsURL.path)
            #expect(detail == "existing settings file is not valid JSON; refusing to overwrite it.")
        } else {
            try PermissionsWriter.remove(from: settingsURL)
        }
        #expect(try String(contentsOf: settingsURL, encoding: .utf8) == body)
    }
}
