// PermissionsWriterTests+MergeAllowAll.swift
//
// merge, the allow-all opt-in, under both namespaces.
// Part of the PermissionsWriter tests; the suite is declared in PermissionsWriterTests.swift.

import Testing
import Foundation
import AriaMCP
@testable import MootInstallerCore

extension PermissionsWriterTests {

    // MARK: - merge (allow-all opt-in) — both namespaces

    @Test("merge creates settings.json and allows every tool, under both namespace prefixes")
    func mergeCreatesFile() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let settingsURL = dir.appendingPathComponent("settings.json")
        try PermissionsWriter.merge(into: settingsURL, toolNames: toolNames)

        let perms = try readPermissions(settingsURL)
        let allow = perms["allow"] as? [String] ?? []
        #expect(allow.count == toolNames.count * 2)
        for tool in toolNames {
            #expect(allow.contains("mcp__mootx01__\(tool)"))
            #expect(allow.contains("mcp__plugin_mootx01_memory__\(tool)"))
        }
    }

    @Test("merge is idempotent and preserves existing + other keys")
    func mergeIdempotentPreserving() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let existing: [String: Any] = [
            "theme": "dark",
            "permissions": ["allow": ["mcp__other__tool"]],
        ]
        let settingsURL = dir.appendingPathComponent("settings.json")
        try JSONSerialization.data(withJSONObject: existing).write(to: settingsURL)

        try PermissionsWriter.merge(into: settingsURL, toolNames: toolNames)
        try PermissionsWriter.merge(into: settingsURL, toolNames: toolNames)

        let data = try Data(contentsOf: settingsURL)
        let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        #expect(obj?["theme"] as? String == "dark")
        let allow = (obj?["permissions"] as? [String: Any])?["allow"] as? [String] ?? []
        #expect(allow.contains("mcp__other__tool"), "existing entry must be preserved")
        #expect(allow.count == toolNames.count * 2 + 1)
    }

    @Test("merge tolerates a leading UTF-8 BOM and preserves existing settings")
    func mergeToleratesUTF8BOM() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        // A settings.json written by Windows PowerShell 5.1's
        // `Set-Content -Encoding UTF8` carries a UTF-8 BOM. JSONSerialization
        // rejects it; without BOM stripping the merge would parse to an empty
        // object and silently overwrite the user's existing settings.
        let settingsURL = dir.appendingPathComponent("settings.json")
        let body: [String: Any] = ["theme": "dark", "permissions": ["allow": ["mcp__other__tool"]]]
        var bytes = Data([0xEF, 0xBB, 0xBF]) // UTF-8 BOM
        bytes.append(try JSONSerialization.data(withJSONObject: body, options: []))
        try bytes.write(to: settingsURL)

        try PermissionsWriter.merge(into: settingsURL, toolNames: toolNames)

        let updated = try Data(contentsOf: settingsURL)
        #expect(Array(updated.prefix(3)) != [0xEF, 0xBB, 0xBF], "BOM should be gone after rewrite")
        let obj = try JSONSerialization.jsonObject(with: updated) as? [String: Any]
        #expect(obj?["theme"] as? String == "dark", "existing top-level keys must survive")
        let allow = (obj?["permissions"] as? [String: Any])?["allow"] as? [String] ?? []
        #expect(allow.contains("mcp__other__tool"), "existing allow entry must survive")
    }
}
