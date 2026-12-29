// PermissionsWriterTests+HasAnyMootEntries.swift
//
// hasAnyMootEntries.
// Part of the PermissionsWriter tests; the suite is declared in PermissionsWriterTests.swift.

import Testing
import Foundation
import AriaMCP
@testable import MootInstallerCore

extension PermissionsWriterTests {

    // MARK: - hasAnyMootEntries

    @Test("hasAnyMootEntries is false for an absent file, empty file, or foreign-only file")
    func hasAnyMootEntriesFalseCases() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        #expect(!PermissionsWriter.hasAnyMootEntries(at: dir.appendingPathComponent("nonexistent.json")))

        let foreignURL = dir.appendingPathComponent("foreign.json")
        try JSONSerialization.data(withJSONObject: ["permissions": ["allow": ["Bash(ls:*)"]]])
            .write(to: foreignURL)
        #expect(!PermissionsWriter.hasAnyMootEntries(at: foreignURL))
    }

    @Test("hasAnyMootEntries is true once any tier carries either namespace prefix")
    func hasAnyMootEntriesTrueCases() throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }

        let directURL = dir.appendingPathComponent("direct.json")
        try JSONSerialization.data(withJSONObject: ["permissions": ["ask": ["mcp__mootx01__moot_memory_search"]]])
            .write(to: directURL)
        #expect(PermissionsWriter.hasAnyMootEntries(at: directURL))

        let pluginURL = dir.appendingPathComponent("plugin.json")
        try JSONSerialization.data(withJSONObject: ["permissions": ["deny": ["mcp__plugin_mootx01_memory__moot_erase_memory"]]])
            .write(to: pluginURL)
        #expect(PermissionsWriter.hasAnyMootEntries(at: pluginURL))
    }
}
